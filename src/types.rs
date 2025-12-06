use chrono::NaiveDate;
use rust_decimal::Decimal;

/// Type alias for monetary values (EUR amounts).
pub type Money = Decimal;

/// Type alias for asset prices.
pub type Price = Decimal;

/// Type alias for asset quantities.
pub type Quantity = Decimal;

/// Asset classification for tax treatment.
/// Different asset classes have different tax rules in Germany.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetClass {
    /// Individual stocks - subject to stock loss pot rules (§ 20 Abs. 6 Satz 4 EStG)
    Stock,
    /// Equity ETFs (>50% stocks) - 30% Teilfreistellung
    EtfEquity,
    /// Mixed ETFs (25-50% stocks) - 15% Teilfreistellung
    EtfMixed,
    /// Bond ETFs (<25% stocks) - 0% Teilfreistellung
    EtfBond,
    /// Cryptocurrency - private disposal transaction (§ 23 EStG), tax-free after 1 year
    Crypto,
    /// Gold ETCs (with Auslieferungsschein) - private disposal transaction (§ 23 EStG), tax-free after 1 year
    GoldEtc,
}

/// A Tax Lot represents a single purchase of an asset held in the portfolio.
/// Multiple lots of the same asset can exist with different acquisition dates and prices.
#[derive(Debug, Clone)]
pub struct TaxLot {
    /// Asset classification for tax treatment
    pub asset_class: AssetClass,
    /// Date when the asset was acquired
    pub date_acquired: NaiveDate,
    /// Number of units held
    pub quantity: Quantity,
    /// Price per unit at acquisition
    pub acquisition_price: Price,
    /// Fees paid at acquisition (included in cost basis)
    pub acquisition_fees: Money,
    /// Accumulated Vorabpauschale base - deducted from gain when sold
    pub accumulated_vap_base: Money,
}

impl TaxLot {
    /// Create a new tax lot with the given parameters.
    pub fn new(
        asset_class: AssetClass,
        date_acquired: NaiveDate,
        quantity: Quantity,
        acquisition_price: Price,
        acquisition_fees: Money,
    ) -> Self {
        Self {
            asset_class,
            date_acquired,
            quantity,
            acquisition_price,
            acquisition_fees,
            accumulated_vap_base: Decimal::ZERO,
        }
    }

    /// Split this lot into two: a sold portion and a remaining portion.
    ///
    /// Proportionally allocates acquisition fees and accumulated VAP base
    /// between the two resulting lots based on quantity ratio.
    ///
    /// # Arguments
    /// * `quantity_to_split` - The quantity for the first (sold) portion
    ///
    /// # Returns
    /// A tuple of (sold_portion, remaining_portion)
    ///
    /// # Panics
    /// Panics if `quantity_to_split` is zero, negative, or exceeds the lot's quantity.
    pub fn split(&self, quantity_to_split: Quantity) -> (TaxLot, TaxLot) {
        assert!(
            quantity_to_split > Decimal::ZERO,
            "Split quantity must be positive"
        );
        assert!(
            quantity_to_split <= self.quantity,
            "Cannot split more than available quantity"
        );

        let ratio = quantity_to_split / self.quantity;

        // Proportionally allocate fees and VAP
        let split_fees = self.acquisition_fees * ratio;
        let split_vap = self.accumulated_vap_base * ratio;

        let sold_portion = TaxLot {
            asset_class: self.asset_class,
            date_acquired: self.date_acquired,
            quantity: quantity_to_split,
            acquisition_price: self.acquisition_price, // Per-unit price stays same
            acquisition_fees: split_fees,
            accumulated_vap_base: split_vap,
        };

        let remaining_portion = TaxLot {
            asset_class: self.asset_class,
            date_acquired: self.date_acquired,
            quantity: self.quantity - quantity_to_split,
            acquisition_price: self.acquisition_price,
            acquisition_fees: self.acquisition_fees - split_fees,
            accumulated_vap_base: self.accumulated_vap_base - split_vap,
        };

        (sold_portion, remaining_portion)
    }
}

/// Tax configuration containing all relevant German tax rates and limits.
#[derive(Debug, Clone)]
pub struct TaxConfig {
    /// Basiszins - base interest rate published by Bundesbank (e.g., 0.0255 for 2.55%)
    pub basiszins: Decimal,
    /// Sparerpauschbetrag - tax-free allowance for capital income (default: 1000 EUR)
    pub allowance_limit: Money,
    /// Freibetrag für private Veräußerungsgewinne (default: 1000 EUR for § 23 EStG)
    pub tax_free_income_limit: Money,
    /// Kirchensteuer rate (0.09 for 9% or 0.08 for Bayern/Baden-Württemberg)
    pub church_tax_rate: Decimal,
    /// Solidaritätszuschlag rate (default: 0.055 for 5.5%)
    pub soli_surcharge: Decimal,
    /// Basisertrag factor for Vorabpauschale calculation (default: 0.7 for 70%)
    pub vap_base_yield_rate: Decimal,
    /// Kapitalertragsteuer/Abgeltungsteuer rate (default: 0.25 for 25%)
    pub capital_gain_tax_rate: Decimal,
    /// Personal income tax rate for § 23 EStG gains (e.g., 0.42 for 42% bracket)
    pub personal_income_tax_rate: Decimal,
}

impl Default for TaxConfig {
    fn default() -> Self {
        Self {
            basiszins: Decimal::new(255, 4),               // 2.55%
            allowance_limit: Decimal::new(1000, 0),        // 1000 EUR
            tax_free_income_limit: Decimal::new(1000, 0),  // 1000 EUR
            church_tax_rate: Decimal::ZERO,                // No church tax by default
            soli_surcharge: Decimal::new(55, 3),           // 5.5%
            vap_base_yield_rate: Decimal::new(7, 1),       // 70%
            capital_gain_tax_rate: Decimal::new(25, 2),    // 25%
            personal_income_tax_rate: Decimal::new(42, 2), // 42%
        }
    }
}

/// Tax buckets (Verlusttöpfe) tracking loss carryforwards and allowance usage.
#[derive(Debug, Default, Clone)]
pub struct TaxBuckets {
    /// Stock loss pot - can ONLY offset stock gains (§ 20 Abs. 6 Satz 4 EStG)
    pub stock_loss_pot: Money,
    /// General loss pot - for ETFs and other capital gains (§ 20 Abs. 6 Satz 2 EStG)
    pub general_loss_pot: Money,
    /// Private disposal loss pot - for crypto/gold held < 1 year (§ 23 EStG)
    pub private_disposal_loss_pot: Money,
    /// Sparerpauschbetrag used so far this year
    pub allowance_used: Money,
    /// Personal income gains from private disposal transactions this year
    /// Used to calculate personal income tax at year-end
    pub personal_income_gains_year_end: Money,
}

/// Result of a tax calculation on a sale.
#[derive(Debug, Clone)]
pub struct TaxResult {
    /// Gross capital gain (proceeds - cost basis)
    pub capital_gain: Money,
    /// Gain after tax treatment (Teilfreistellung, loss buckets, allowance)
    pub taxable_gain: Money,
    /// Actual tax amount due
    pub tax_due: Money,
    /// Whether this was a tax-free sale (e.g., crypto held > 1 year)
    pub is_tax_free: bool,
}
