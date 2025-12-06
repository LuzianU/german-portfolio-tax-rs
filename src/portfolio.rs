use std::collections::{HashMap, VecDeque};

use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;

use crate::engine::GermanTaxEngine;
use crate::types::{Money, Price, Quantity, TaxLot, TaxResult};
use crate::AssetClass;

/// Result of a sale operation containing tax information for all lots sold.
#[derive(Debug, Clone)]
pub struct SaleResult {
    /// Individual tax results for each lot (or partial lot) sold
    pub lot_results: Vec<TaxResult>,
    /// Total capital gain across all lots
    pub total_capital_gain: Money,
    /// Total taxable gain across all lots
    pub total_taxable_gain: Money,
    /// Total tax due across all lots
    pub total_tax_due: Money,
    /// Number of lots consumed (including partial lots)
    pub lots_consumed: usize,
}

/// Errors that can occur during a sale operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaleError {
    /// The specified asset was not found in the portfolio
    AssetNotFound(String),
    /// Insufficient quantity available to complete the sale
    InsufficientQuantity {
        /// Quantity requested to sell
        requested: Quantity,
        /// Quantity available in portfolio
        available: Quantity,
    },
}

impl std::fmt::Display for SaleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaleError::AssetNotFound(asset_id) => {
                write!(f, "Asset '{}' not found in portfolio", asset_id)
            }
            SaleError::InsufficientQuantity {
                requested,
                available,
            } => {
                write!(
                    f,
                    "Insufficient quantity: requested {}, available {}",
                    requested, available
                )
            }
        }
    }
}

impl std::error::Error for SaleError {}

/// A portfolio holding tax lots organized by asset.
///
/// Uses `VecDeque` for efficient FIFO operations as required by German tax law
/// (§ 20 Abs. 4 Satz 7 EStG).
#[derive(Debug, Default, Clone)]
pub struct Portfolio {
    /// Holdings keyed by asset identifier (ISIN, ticker, etc.)
    holdings: HashMap<String, VecDeque<TaxLot>>,
}

/// Yearly prices for an asset (used for Vorabpauschale).
#[derive(Debug, Clone, Copy)]
pub struct YearPrices {
    /// Price on January 1st (or closest trading day)
    pub start: Price,
    /// Price on December 31st (or closest trading day)
    pub end: Price,
}

impl Portfolio {
    /// Create a new empty portfolio.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a new lot to the portfolio.
    ///
    /// Lots are added to the back of the queue for the asset, maintaining
    /// FIFO order (oldest lots at the front).
    pub fn add_lot(&mut self, asset_id: impl Into<String>, lot: TaxLot) {
        self.holdings
            .entry(asset_id.into())
            .or_default()
            .push_back(lot);
    }

    /// Get the total quantity held for an asset.
    /// Returns `None` if the asset is not in the portfolio.
    pub fn quantity_held(&self, asset_id: &str) -> Option<Quantity> {
        self.holdings
            .get(asset_id)
            .map(|lots| lots.iter().map(|lot| lot.quantity).sum())
    }

    /// Get all lots for an asset (for inspection/reporting).
    pub fn get_lots(&self, asset_id: &str) -> Option<&VecDeque<TaxLot>> {
        self.holdings.get(asset_id)
    }

    /// Get mutable access to lots for an asset (for VAP processing).
    pub fn get_lots_mut(&mut self, asset_id: &str) -> Option<&mut VecDeque<TaxLot>> {
        self.holdings.get_mut(asset_id)
    }

    /// Get all asset IDs in the portfolio.
    pub fn asset_ids(&self) -> impl Iterator<Item = &String> {
        self.holdings.keys()
    }

    /// Sell a specified quantity of an asset using FIFO ordering.
    ///
    /// This consumes lots front-to-back (oldest first), splitting the last
    /// lot if necessary for partial sales. Sale fees are allocated
    /// proportionally across all lots sold.
    ///
    /// # Arguments
    /// * `engine` - The tax engine to use for calculations
    /// * `asset_id` - Identifier of the asset to sell
    /// * `quantity` - Number of units to sell
    /// * `sale_price` - Price per unit at sale
    /// * `sale_date` - Date of the sale
    /// * `sale_fees` - Total fees for the sale (allocated proportionally)
    ///
    /// # Returns
    /// A `SaleResult` containing tax information for all lots sold, or a `SaleError`.
    pub fn sell(
        &mut self,
        engine: &mut GermanTaxEngine,
        asset_id: &str,
        quantity: Quantity,
        sale_price: Price,
        sale_date: NaiveDate,
        sale_fees: Money,
    ) -> Result<SaleResult, SaleError> {
        // Validate we have the asset
        let lots = self
            .holdings
            .get_mut(asset_id)
            .ok_or_else(|| SaleError::AssetNotFound(asset_id.to_string()))?;

        // Validate sufficient quantity
        let available: Quantity = lots.iter().map(|l| l.quantity).sum();
        if available < quantity {
            return Err(SaleError::InsufficientQuantity {
                requested: quantity,
                available,
            });
        }

        let mut remaining_to_sell = quantity;
        let mut lots_to_process: Vec<TaxLot> = Vec::new();

        // Collect lots to sell (FIFO order - oldest first)
        while remaining_to_sell > Decimal::ZERO {
            let lot = lots.front_mut().expect("validated sufficient quantity");

            if lot.quantity <= remaining_to_sell {
                // Consume entire lot
                remaining_to_sell -= lot.quantity;
                lots_to_process.push(lots.pop_front().unwrap());
            } else {
                // Partial lot - split it
                let (sold_portion, remaining_portion) = lot.split(remaining_to_sell);
                lots_to_process.push(sold_portion);
                *lot = remaining_portion;
                remaining_to_sell = Decimal::ZERO;
            }
        }

        // Calculate proportional sale fees for each lot
        let total_quantity_sold: Quantity = lots_to_process.iter().map(|l| l.quantity).sum();

        let mut lot_results = Vec::new();
        let mut total_capital_gain = Decimal::ZERO;
        let mut total_taxable_gain = Decimal::ZERO;
        let mut total_tax_due = Decimal::ZERO;

        for lot in &lots_to_process {
            // Proportional fee allocation
            let lot_fee_share = sale_fees * (lot.quantity / total_quantity_sold);

            let result = engine.calculate_tax_on_sale(lot, sale_price, sale_date, lot_fee_share);
            total_capital_gain += result.capital_gain;
            total_taxable_gain += result.taxable_gain;
            total_tax_due += result.tax_due;
            lot_results.push(result);
        }

        // Clean up empty asset entries
        if lots.is_empty() {
            self.holdings.remove(asset_id);
        }

        Ok(SaleResult {
            lot_results,
            total_capital_gain,
            total_taxable_gain,
            total_tax_due,
            lots_consumed: lots_to_process.len(),
        })
    }

    /// Run Vorabpauschale processing for all ETF holdings using pre-provided prices.
    ///
    /// - Uses year-start price from the provided map for lots acquired before the year.
    /// - Uses the lot's acquisition price as the start price when acquired during the year
    ///   (matches pro-rata rule in the tax guide).
    /// - Uses the provided year-end price for all lots.
    ///
    /// Returns the total VAP tax due across all ETF holdings.
    pub fn run_year_end_vap_with_prices(
        &mut self,
        engine: &mut GermanTaxEngine,
        year: i32,
        prices: &HashMap<String, YearPrices>,
    ) -> Result<Money, String> {
        let mut total_vap_tax = Decimal::ZERO;

        // Collect asset ids to avoid borrow checker issues during mutation.
        let asset_ids: Vec<String> = self.asset_ids().cloned().collect();

        for asset_id in asset_ids {
            let Some(lots) = self.get_lots_mut(&asset_id) else {
                continue;
            };

            // Skip non-ETFs quickly.
            if !lots.iter().any(|lot| {
                matches!(
                    lot.asset_class,
                    AssetClass::EtfEquity | AssetClass::EtfMixed | AssetClass::EtfBond
                )
            }) {
                continue;
            }

            let price_entry = prices
                .get(&asset_id)
                .ok_or_else(|| format!("Missing prices for asset '{}'", asset_id))?;

            let mut prices_start = Vec::with_capacity(lots.len());
            let mut prices_end = Vec::with_capacity(lots.len());

            for lot in lots.iter() {
                let start_price = if lot.date_acquired.year() == year {
                    // Mid-year acquisition: use acquisition price as start for pro-rata
                    lot.acquisition_price
                } else {
                    price_entry.start
                };
                prices_start.push(start_price);
                prices_end.push(price_entry.end);
            }

            let slice = lots.make_contiguous();
            total_vap_tax += engine.process_year_end_vap(slice, year, &prices_start, &prices_end);
        }

        Ok(total_vap_tax)
    }

    /// Run year-end personal income tax processing for private disposal assets.
    ///
    /// Delegates to the tax engine to calculate tax on accumulated crypto/gold
    /// gains that were held less than one year.
    ///
    /// # Returns
    /// Total personal income tax due for the year.
    pub fn run_year_end_personal_income(&mut self, engine: &mut GermanTaxEngine) -> Money {
        engine.process_year_end_personal_income()
    }
}
