mod engine;
mod portfolio;
mod types;

#[cfg(test)]
mod tests;

pub use engine::GermanTaxEngine;
pub use portfolio::{Portfolio, SaleError, SaleResult, YearPrices};
pub use types::{AssetClass, Money, Price, Quantity, TaxBuckets, TaxConfig, TaxLot, TaxResult};

// Re-export commonly used dependencies for convenience
pub use chrono::NaiveDate;
pub use rust_decimal::Decimal;
