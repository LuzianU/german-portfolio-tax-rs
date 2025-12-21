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

use pyo3::prelude::*;

#[pymodule]
fn german_portfolio_tax(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<AssetClass>()?;
    m.add_class::<TaxLot>()?;
    m.add_class::<TaxConfig>()?;
    m.add_class::<TaxBuckets>()?;
    m.add_class::<TaxResult>()?;
    m.add_class::<Portfolio>()?;
    m.add_class::<SaleResult>()?;
    m.add_class::<YearPrices>()?;
    m.add_class::<GermanTaxEngine>()?;
    Ok(())
}
