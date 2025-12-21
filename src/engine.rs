use chrono::{Datelike, NaiveDate};
use pyo3::prelude::*;
use rust_decimal::Decimal;

use crate::types::{AssetClass, Money, Price, TaxBuckets, TaxConfig, TaxLot, TaxResult};

/// The German Tax Engine handles all tax calculations for portfolio transactions.
///
/// It maintains state across operations, tracking loss pots and allowance usage.
#[pyclass]
#[derive(Debug)]
pub struct GermanTaxEngine {
    /// Tax configuration with rates and limits
    #[pyo3(get)]
    pub config: TaxConfig,
    /// Tax buckets tracking losses and allowance
    #[pyo3(get)]
    pub buckets: TaxBuckets,
}

#[pymethods]
impl GermanTaxEngine {
    /// Create a new tax engine with the given configuration (Python constructor).
    #[new]
    pub fn new_python(config: TaxConfig) -> Self {
        Self {
            config,
            buckets: TaxBuckets::default(),
        }
    }

    /// Create a new tax engine with default configuration.
    #[staticmethod]
    pub fn with_defaults() -> Self {
        Self::new(TaxConfig::default())
    }

    /// Calculate the tax due on selling a lot.
    #[pyo3(name = "calculate_tax_on_sale", signature = (lot, sale_price, sale_date, sale_fees=0.0))]
    pub fn calculate_tax_on_sale_python(
        &mut self,
        lot: &TaxLot,
        sale_price: f64,
        sale_date: NaiveDate,
        sale_fees: f64,
    ) -> TaxResult {
        let sale_price_dec = Decimal::from_f64_retain(sale_price).unwrap_or_default();
        let sale_fees_dec = Decimal::from_f64_retain(sale_fees).unwrap_or_default();
        self.calculate_tax_on_sale(lot, sale_price_dec, sale_date, sale_fees_dec)
    }

    #[pyo3(name = "reset_year")]
    pub fn reset_year_python(&mut self) {
        self.reset_year();
    }

    /// Process year-end Vorabpauschale (prepayment tax) for ETF lots.
    #[pyo3(name = "process_year_end_vap")]
    pub fn process_year_end_vap_python(
        &mut self,
        lots: Vec<PyRefMut<'_, TaxLot>>,
        year: i32,
        prices_start: Vec<f64>,
        prices_end: Vec<f64>,
    ) -> f64 {
        use rust_decimal::prelude::ToPrimitive;

        let mut rust_lots: Vec<TaxLot> = lots.iter().map(|l| (**l).clone()).collect();
        let rust_prices_start: Vec<Decimal> = prices_start
            .iter()
            .map(|&p| Decimal::from_f64_retain(p).unwrap_or_default())
            .collect();
        let rust_prices_end: Vec<Decimal> = prices_end
            .iter()
            .map(|&p| Decimal::from_f64_retain(p).unwrap_or_default())
            .collect();

        let tax =
            self.process_year_end_vap(&mut rust_lots, year, &rust_prices_start, &rust_prices_end);

        // Update the original lots
        for (mut py_lot, rust_lot) in lots.into_iter().zip(rust_lots) {
            *py_lot = rust_lot;
        }

        tax.to_f64().unwrap_or(0.0)
    }

    /// Process year-end personal income tax for private disposal transactions.
    #[pyo3(name = "process_year_end_personal_income")]
    pub fn process_year_end_personal_income_python(&mut self) -> f64 {
        use rust_decimal::prelude::ToPrimitive;
        self.process_year_end_personal_income()
            .to_f64()
            .unwrap_or(0.0)
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self)
    }
}

impl GermanTaxEngine {
    /// Create a new tax engine with the given configuration (Rust constructor).
    pub fn new(config: TaxConfig) -> Self {
        Self {
            config,
            buckets: TaxBuckets::default(),
        }
    }

    // ========================================================================
    // INTERNAL: Tax Factor Calculations
    // ========================================================================

    /// Calculate the total tax factor (Gesamtsteuerfaktor).
    /// This accounts for church tax deductibility and solidarity surcharge.
    fn calculate_total_tax_factor(&self) -> Decimal {
        // KEST reduction due to Church Tax deductibility
        let effective_kest_rate = self.config.capital_gain_tax_rate
            / (Decimal::ONE + self.config.capital_gain_tax_rate * self.config.church_tax_rate);

        // Total Factor = Effective KEST + Soli on KEST + Church Tax on KEST
        effective_kest_rate
            * (Decimal::ONE + self.config.soli_surcharge + self.config.church_tax_rate)
    }

    // ========================================================================
    // INTERNAL: Teilfreistellung (Partial Exemption)
    // ========================================================================

    /// Apply Teilfreistellung (partial exemption) based on asset class.
    /// Returns the taxable portion of the gain.
    fn apply_teilfreistellung(&self, gain: Money, asset_class: AssetClass) -> Money {
        let exemption_rate = match asset_class {
            AssetClass::EtfEquity => Decimal::new(30, 2), // 30% exempt
            AssetClass::EtfMixed => Decimal::new(15, 2),  // 15% exempt
            AssetClass::EtfBond => Decimal::ZERO,         // 0% exempt
            AssetClass::Stock => Decimal::ZERO,           // No exemption for stocks
            AssetClass::Crypto => Decimal::ZERO,          // No exemption for crypto
            AssetClass::GoldEtc => Decimal::ZERO,         // No exemption for gold
        };

        // Taxable amount = Gain × (1 - Exemption Rate)
        gain * (Decimal::ONE - exemption_rate)
    }

    // ========================================================================
    // INTERNAL: Sparerpauschbetrag (Allowance)
    // ========================================================================

    /// Apply Sparerpauschbetrag (tax-free allowance).
    /// Returns the amount that remains taxable after applying the allowance.
    fn apply_allowance(&mut self, gain: Money) -> Money {
        let available_allowance = self.config.allowance_limit - self.buckets.allowance_used;

        // Allowance exhausted
        if available_allowance <= Decimal::ZERO {
            return gain;
        }

        // Entire gain is covered by allowance
        if gain <= available_allowance {
            self.buckets.allowance_used += gain;
            return Decimal::ZERO;
        }

        // Partial coverage
        let taxable_gain = gain - available_allowance;
        self.buckets.allowance_used += available_allowance;

        taxable_gain
    }

    // ========================================================================
    // INTERNAL: Verlusttöpfe (Loss Buckets)
    // ========================================================================

    /// Apply loss bucket offsets and return the taxable amount.
    /// If gain is negative, it's added to the appropriate loss pot.
    ///
    /// German tax law (§ 20 Abs. 6 EStG) rules:
    /// - Stock losses can ONLY offset stock gains (Satz 4 restriction)
    /// - General losses (ETF etc.) can offset ANY capital gains including stocks
    /// - Private disposal losses can only offset private disposal gains
    fn apply_loss_bucket_offsets(&mut self, gain: Money, asset_class: AssetClass) -> Money {
        // Handle losses: add to the appropriate loss pot
        if gain <= Decimal::ZERO {
            let loss_pot_ref = match asset_class {
                AssetClass::Stock => &mut self.buckets.stock_loss_pot,
                AssetClass::EtfEquity | AssetClass::EtfMixed | AssetClass::EtfBond => {
                    &mut self.buckets.general_loss_pot
                }
                AssetClass::Crypto | AssetClass::GoldEtc => {
                    &mut self.buckets.private_disposal_loss_pot
                }
            };
            *loss_pot_ref += gain.abs();
            return Decimal::ZERO;
        }

        // Handle gains: offset against available losses
        let mut remaining_gain = gain;

        match asset_class {
            AssetClass::Stock => {
                // Stock gains can be offset by:
                // 1. Stock loss pot (specific pot)
                // 2. General loss pot (§ 20 Abs. 6 Satz 2 - general capital losses)
                let stock_offset = std::cmp::min(remaining_gain, self.buckets.stock_loss_pot);
                self.buckets.stock_loss_pot -= stock_offset;
                remaining_gain -= stock_offset;

                if remaining_gain > Decimal::ZERO {
                    let general_offset =
                        std::cmp::min(remaining_gain, self.buckets.general_loss_pot);
                    self.buckets.general_loss_pot -= general_offset;
                    remaining_gain -= general_offset;
                }
            }
            AssetClass::EtfEquity | AssetClass::EtfMixed | AssetClass::EtfBond => {
                // ETF gains can ONLY be offset by general loss pot
                // (Stock losses are restricted to stock gains only by Satz 4)
                let general_offset = std::cmp::min(remaining_gain, self.buckets.general_loss_pot);
                self.buckets.general_loss_pot -= general_offset;
                remaining_gain -= general_offset;
            }
            AssetClass::Crypto | AssetClass::GoldEtc => {
                // Private disposal gains can only be offset by private disposal losses
                let private_offset =
                    std::cmp::min(remaining_gain, self.buckets.private_disposal_loss_pot);
                self.buckets.private_disposal_loss_pot -= private_offset;
                remaining_gain -= private_offset;
            }
        }

        remaining_gain
    }

    // ========================================================================
    // INTERNAL: Helper Methods
    // ========================================================================

    /// Check if the asset class is an ETF (subject to Vorabpauschale).
    fn is_etf(asset_class: AssetClass) -> bool {
        matches!(
            asset_class,
            AssetClass::EtfEquity | AssetClass::EtfMixed | AssetClass::EtfBond
        )
    }

    /// Check if the lot qualifies for tax-free treatment.
    /// Private disposal transactions (crypto, gold ETC) are tax-free if held > 1 year.
    pub fn is_tax_free(&self, lot: &TaxLot, sale_date: NaiveDate) -> bool {
        if matches!(lot.asset_class, AssetClass::GoldEtc | AssetClass::Crypto) {
            let held = sale_date - lot.date_acquired;
            if held.num_days() >= 365 {
                return true;
            }
        }
        false
    }

    /// Check if the lot is subject to personal income tax (§ 23 EStG).
    fn is_subject_to_personal_income_tax(asset_class: AssetClass) -> bool {
        matches!(asset_class, AssetClass::GoldEtc | AssetClass::Crypto)
    }

    // ========================================================================
    // PUBLIC API: Sale Tax Calculation
    // ========================================================================

    /// Calculate the tax due on selling a lot.
    ///
    /// # Arguments
    /// * `lot` - The tax lot being sold
    /// * `sale_price` - Price per unit at sale
    /// * `sale_date` - Date of the sale
    /// * `sale_fees` - Fees paid for the sale (reduces taxable gain)
    ///
    /// # Returns
    /// A `TaxResult` containing the capital gain, taxable gain, and tax due.
    pub fn calculate_tax_on_sale(
        &mut self,
        lot: &TaxLot,
        sale_price: Decimal,
        sale_date: NaiveDate,
        sale_fees: Money,
    ) -> TaxResult {
        // Check for tax-free sale (crypto/gold held > 1 year)
        if self.is_tax_free(lot, sale_date) {
            let proceeds = lot.quantity.abs() * sale_price;
            let cost_basis =
                lot.quantity.abs() * lot.acquisition_price + lot.acquisition_fees + sale_fees;
            return TaxResult {
                capital_gain: proceeds - cost_basis,
                taxable_gain: Decimal::ZERO,
                tax_due: Decimal::ZERO,
                is_tax_free: true,
            };
        }

        // Calculate capital gain
        // Cost basis includes acquisition fees; sale fees also reduce the gain
        let proceeds = lot.quantity.abs() * sale_price;
        let cost_basis =
            lot.quantity.abs() * lot.acquisition_price + lot.acquisition_fees + sale_fees;
        let capital_gain = proceeds - cost_basis;

        // Handle losses
        if capital_gain < Decimal::ZERO {
            // Adjust the capital gain by the accumulated VAP base (- because we increase the loss)
            let adjusted_gain = capital_gain - lot.accumulated_vap_base;

            // Apply symmetrical Teilfreistellung for losses
            let loss_after_teilfreistellung =
                self.apply_teilfreistellung(adjusted_gain, lot.asset_class);

            // Add to loss pot
            self.apply_loss_bucket_offsets(loss_after_teilfreistellung, lot.asset_class);

            return TaxResult {
                capital_gain,
                taxable_gain: Decimal::ZERO,
                tax_due: Decimal::ZERO,
                is_tax_free: false,
            };
        }

        // Deduct accumulated VAP base (already taxed via Vorabpauschale)
        let adjusted_gain = capital_gain - lot.accumulated_vap_base;

        // Handle personal income tax assets (crypto, gold)
        if Self::is_subject_to_personal_income_tax(lot.asset_class) {
            self.buckets.personal_income_gains_year_end += adjusted_gain;
            return TaxResult {
                capital_gain,
                taxable_gain: adjusted_gain,
                tax_due: Decimal::ZERO, // Tax calculated at year-end
                is_tax_free: false,
            };
        }

        // Standard capital gains tax calculation
        // Apply Teilfreistellung
        let taxable_profit = self.apply_teilfreistellung(adjusted_gain, lot.asset_class);

        // Apply loss bucket offsets
        let taxable_profit = self.apply_loss_bucket_offsets(taxable_profit, lot.asset_class);

        // Apply allowance
        let taxable_profit = self.apply_allowance(taxable_profit);

        // Calculate tax
        let tax_due = taxable_profit * self.calculate_total_tax_factor();

        TaxResult {
            capital_gain,
            taxable_gain: taxable_profit,
            tax_due,
            is_tax_free: false,
        }
    }

    // ========================================================================
    // PUBLIC API: Year-End Processing
    // ========================================================================

    /// Process year-end Vorabpauschale (prepayment tax) for ETF lots.
    ///
    /// # Arguments
    /// * `lots` - Mutable slice of tax lots (VAP base will be updated)
    /// * `year` - The tax year to process
    /// * `prices_start` - Price at start of year for each lot (or acquisition date if within year)
    /// * `prices_end` - Price at end of year for each lot
    ///
    /// # Returns
    /// Total VAP tax due for the year.
    pub fn process_year_end_vap(
        &mut self,
        lots: &mut [TaxLot],
        year: i32,
        prices_start: &[Price],
        prices_end: &[Price],
    ) -> Money {
        assert_eq!(
            lots.len(),
            prices_start.len(),
            "Number of lots must match number of start prices"
        );
        assert_eq!(
            lots.len(),
            prices_end.len(),
            "Number of lots must match number of end prices"
        );

        let mut total_vap_tax = Decimal::ZERO;

        // VAP rate = Base Yield Rate × Basiszins
        if self.config.basiszins <= Decimal::ZERO {
            return Decimal::ZERO;
        }

        let vap_rate = self.config.vap_base_yield_rate * self.config.basiszins;

        for ((lot, &price_start), &price_end) in lots.iter_mut().zip(prices_start).zip(prices_end) {
            // Only ETFs are subject to Vorabpauschale
            if !Self::is_etf(lot.asset_class) {
                continue;
            }

            let value_start = lot.quantity.abs() * price_start;

            // Calculate months held during the year (pro-rata)
            let months_held = if lot.date_acquired.year() == year {
                13 - lot.date_acquired.month() as i64
            } else {
                12
            };

            // Calculate base VAP (before cap)
            let vap_base =
                value_start * vap_rate * Decimal::new(months_held, 0) / Decimal::new(12, 0);

            // Cap VAP at actual unrealized gain
            let value_end = lot.quantity.abs() * price_end;
            let unrealized_gain = value_end - value_start;

            // Skip if unrealized gain is negative
            if unrealized_gain < Decimal::ZERO {
                continue;
            }

            let vap_capped = std::cmp::min(vap_base, unrealized_gain.max(Decimal::ZERO));

            // Apply Teilfreistellung
            let vap_to_be_taxed = self.apply_teilfreistellung(vap_capped, lot.asset_class);

            // Apply loss bucket offsets
            let vap_to_be_taxed = self.apply_loss_bucket_offsets(vap_to_be_taxed, lot.asset_class);

            // Apply allowance
            let vap_to_be_taxed = self.apply_allowance(vap_to_be_taxed);

            // Calculate tax
            let vap_tax = vap_to_be_taxed * self.calculate_total_tax_factor();
            total_vap_tax += vap_tax;

            // Store the capped VAP in lot's memory (deducted from gain when sold)
            lot.accumulated_vap_base += vap_capped;
        }

        total_vap_tax
    }

    /// Process year-end personal income tax for private disposal transactions.
    ///
    /// # Returns
    /// Total personal income tax due for the year.
    pub fn process_year_end_personal_income(&mut self) -> Money {
        let gains = self.buckets.personal_income_gains_year_end;

        // Handle losses
        if gains < Decimal::ZERO {
            self.apply_loss_bucket_offsets(gains, AssetClass::Crypto);
            return Decimal::ZERO;
        }

        // Check against tax-free limit (hard limit)
        if gains <= self.config.tax_free_income_limit {
            return Decimal::ZERO;
        }

        // Calculate personal income tax
        let est = gains * self.config.personal_income_tax_rate;
        let soli = est * self.config.soli_surcharge;
        let church = est * self.config.church_tax_rate;
        let total_tax = est + soli + church;

        // Apply loss bucket offsets
        let tax_after_losses = self.apply_loss_bucket_offsets(total_tax, AssetClass::Crypto);

        // Apply allowance
        self.apply_allowance(tax_after_losses)
    }

    /// Reset yearly tracking for a new tax year.
    /// Should be called at the start of each new year.
    pub fn reset_year(&mut self) {
        self.buckets.allowance_used = Decimal::ZERO;
        self.buckets.personal_income_gains_year_end = Decimal::ZERO;
    }

    // ========================================================================
    // PUBLIC API: State Access
    // ========================================================================

    /// Get a reference to the current tax buckets.
    pub fn buckets(&self) -> &TaxBuckets {
        &self.buckets
    }

    /// Get a mutable reference to the tax buckets.
    pub fn buckets_mut(&mut self) -> &mut TaxBuckets {
        &mut self.buckets
    }

    /// Get a reference to the tax configuration.
    pub fn config(&self) -> &TaxConfig {
        &self.config
    }
}
