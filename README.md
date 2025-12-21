# german-portfolio-tax-rs

A Rust and Python library that models the German investment tax system end-to-end: capital gains with Teilfreistellung, Vorabpauschale for ETFs, Verlusttöpfe, Sparerpauschbetrag, and §23 EStG handling for crypto/gold.

> **📚 For detailed information about German tax law and how this library implements it, see the [German Tax Guide](GERMAN_TAX_GUIDE.md).**

## Features

- **Capital Gains Tax** (Kapitalertragsteuer/Abgeltungsteuer) calculation on asset sales
- **Portfolio Management** - Track holdings by asset with automatic FIFO ordering
- **Partial Sales** - Sell any quantity with automatic lot splitting
- **Vorabpauschale** - Annual prepayment tax on ETF holdings
- **Personal Income Tax** for private disposal transactions (§ 23 EStG) like crypto and gold
- **Teilfreistellung** - Partial tax exemptions for equity ETFs (30%), mixed ETFs (15%)
- **Verlusttöpfe** - Separate loss bucket tracking for stocks, ETFs, and private disposals
- **Sparerpauschbetrag** - Tax-free allowance tracking (1,000 EUR default)
- **Tax-free holding periods** - Crypto and gold (with Auslieferungsschein) ETCs are tax-free after 1 year

## Installation

### Rust
Add this to your `Cargo.toml`:

```toml
[dependencies]
german-portfolio-tax-rs = { git = "https://github.com/LuzianU/german-portfolio-tax-rs.git" }
```

### Python
You can install the Python bindings directly from GitHub using `pip` or `uv`. Note that you must have the Rust toolchain installed on your system to compile the extension.

```bash
# Using pip
pip install git+https://github.com/LuzianU/german-portfolio-tax-rs.git

# Using uv
uv add git+https://github.com/LuzianU/german-portfolio-tax-rs.git
```

## Usage

### Rust Example
This example walks through a multi-year ETF scenario covering Vorabpauschale, partial sales with FIFO, loss bucket handling, allowance usage, and final taxation.

```rust
use std::collections::HashMap;

use chrono::NaiveDate;
use german_portfolio_tax_rs::*;
use rust_decimal_macros::dec;

fn main() {
    let mut portfolio = Portfolio::new();
    let mut engine = GermanTaxEngine::new(TaxConfig {
        basiszins: dec!(0.0255),        // Basiszins of 2.55%
        allowance_limit: dec!(1_000.0), // Sparerpauschbetrag of 1_000 EUR
        church_tax_rate: dec!(0.0),     // No church tax
        ..Default::default()
    });

    // =====================================================================
    // Initial state: General loss pot is 0
    // =====================================================================
    assert_eq!(engine.buckets.general_loss_pot, dec!(0.0));

    // =====================================================================
    // Jan 1, 2023: Buy 100 ETF shares @ 50 € + 10 € fees
    // =====================================================================
    portfolio.add_lot(
        "ETF",
        TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
            dec!(100.0),
            dec!(50.0),
            dec!(10.0),
        ),
    );
    // Total acquisition cost: 100 × 50 + 10 = 5_010 €

    // =====================================================================
    // Jun 1, 2023: Buy 50 more shares @ 60 € + 5 € fees
    // =====================================================================
    portfolio.add_lot(
        "ETF",
        TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(),
            dec!(50.0),
            dec!(60.0),
            dec!(5.0),
        ),
    );
    // Total acquisition cost: 50 × 60 + 5 = 3_005 €
    // → Total holding on Dec 31, 2023: 150 shares, total cost 8_015 €

    // =====================================================================
    // Year-end 2023: Personal income tax calculation
    // =====================================================================
    let personal_income_tax = portfolio.run_year_end_personal_income(&mut engine);
    assert_eq!(personal_income_tax.round_dp(2), dec!(0.0));

    // =====================================================================
    // Reset the year -> allowance (Sparerpauschbetrag) and gains from private disposal transactions are reset to 0
    // =====================================================================
    engine.reset_year();

    // =====================================================================
    // Start of year 2024: Vorabpauschale (VAP) calculation for the year 2023
    // =====================================================================
    let prices_2023 = HashMap::from([(
        "ETF".to_string(),
        YearPrices {
            start: dec!(50.0), // Value per share on Jan 1, 2023
            end: dec!(70.0),   // Value per share on Dec 31, 2023
        },
    )]);

    let vap_tax = portfolio
        .run_year_end_vap_with_prices(&mut engine, 2023, &prices_2023)
        .unwrap();

    // VAP Calculation:
    // 1. Calculate Basisertrag (Base Yield): V = Start Value * 2.55% * 0.7
    //    * Lot 1 (Full Year): 100 shares * 50.0 € * 2.55% * 0.7 = 89.25 €
    //    * Lot 2 (7/12 Pro-Rata, using 60.0 cost as start): 50 shares * 60.0 € * 2.55% * 0.7 * (7/12) ≈ 31.24 €
    // 2. Cap VAP at Actual Appreciation: (End Price 70.0 € - Start Price 50.0 €) * Units
    //    * Lot 1 Appreciation: (70.0 € - 50.0 €) * 100 = 2_000.0 € (Cap is 89.25 €)
    //    * Lot 2 Appreciation: (70.0 € - 60.0 €) * 50 = 500.0 € (Cap is 31.24 €)
    // 3. Apply Partial Exemption (30% ETF Teilfreistellung):
    //    * Total VAP Pre-TFS: 89.25 € + 31.24 € = 120.49 €
    //    * Total VAP: 120.49 € * 70% ≈ 84.34 €
    // 4. Apply loss bucket offsets:
    //    * Current loss bucket: 0 €
    //    * Total VAP: 84.34 € - 0 € = 84.34 €
    // 5. Apply allowance (Sparerpauschbetrag):
    //    * Current allowance: 1_000.0 €
    //    * Remaining allowance: 1_000.0 € - 84.34 € = 915.66 €
    //    * Total VAP: 0 €
    // 4. Calculate Final Tax (at 26.375% Effective Rate):
    //    * Total VAP Tax Due: 0 € * 26.375% = 0 €

    assert_eq!(vap_tax.round_dp(2), dec!(0.0));
    assert_eq!(engine.buckets.allowance_used.round_dp(2), dec!(84.34));

    // =====================================================================
    // Apr 1, 2024: Sell 60 shares at a loss @ 40 € + 2 € fees
    // =====================================================================
    let loss_result = portfolio
        .sell(
            &mut engine,
            "ETF",
            dec!(60.0),
            dec!(40.0),
            NaiveDate::from_ymd_opt(2024, 4, 1).unwrap(),
            dec!(2.0),
        )
        .unwrap();

    // FIFO applies → sell oldest lots first:
    //   • All 100 shares from Jan 2023: cost = 5_010 € (incl. 10 € fees)
    //   • But we only sell 60 → pro-rata cost = 60/100 × 5_010 = 3_006 €
    //   • Remaining 40 shares from Jan lot keep 2_004 € cost
    //   • Net Proceeds: 60 shares * 40.0 € - 2.0 € fees = 2_398 €
    //   • Gross Loss: 2_398 € - 3_006 € = -608.0 €
    //   • Offset the loss by the accumulated (pro-rata) capped VAP: 89.25 € * 60/100 = 53.55 €
    //   • Adjusted loss: -608.0 € - 53.55 € = -661.55 €
    //   • Apply Teilfreistellung (30%): Loss after TFS = -661.55 € * 70% = -463.09 €
    //   • Loss added to General Loss Pot: 463.09 €

    assert_eq!(engine.buckets.general_loss_pot.round_dp(2), dec!(463.08));
    assert_eq!(loss_result.total_capital_gain.round_dp(2), dec!(-608.00));

    // =====================================================================
    // Nov 1, 2024: Sell the whole portfolio (remaining 90 shares) at 80 € + 15 € fees
    // =====================================================================
    let result = portfolio
        .sell(
            &mut engine,
            "ETF",
            dec!(90.0),
            dec!(80.0),
            NaiveDate::from_ymd_opt(2024, 11, 1).unwrap(),
            dec!(15.0),
        )
        .unwrap();

    // Remaining holdings sold (90 shares):
    //   • 40 shares from Lot 1 (Jan 2023): Remaining Cost Basis = 40/100 * 5_010 € = 2_004 €
    //   • 50 shares from Lot 2 (Jun 2023): Full Cost Basis = 3_005 €
    //   • Total Cost Basis: 2_004 € + 3_005 € = 5_009 €
    //   • Net Proceeds: 90 shares * 80.0 € - 15.0 € fees = 7_185 €
    //   • Gross Gain: 7_185 € - 5_009 € = 2_176 €
    // Deduction of remaining Vorabpauschale (VAP):
    //   • Lot 1 VAP remaining: 89.25 € - 53.55 € (used in first sale) = 35.70 €
    //   • Lot 2 VAP remaining: 31.24 € (all used now) = 31.24 €
    //   • Total VAP to deduct: 35.70 € + 31.24 € = 66.94 €
    //   • Adjusted Gross Gain (for tax calculation): 2_176 € - 66.94 € = 2_109.06 €
    // 1. Apply Teilfreistellung (30%):
    //   • Taxable Gain Pre-Offset: 2_109.06 € * 70% ≈ 1_476.34 €
    // 2. Offsets (Loss Bucket and Allowance):
    //   • General Loss Pot Offset: 1_476.34 € - 463.09 € (General Loss Pot) = 1_013.25 €
    //   • Sparerpauschbetrag Offset: 1_013.25 € - 915.66 € (Remaining Allowance) ≈ 97.59 €
    //   • Remaining Taxable Amount: 97.59 €
    // 3. Final Tax Calculation (at 26.375% Effective Rate):
    //   • Total Tax Due: 97.59 € * 26.375% ≈ 25.79 €

    assert_eq!(result.total_capital_gain.round_dp(2), dec!(2_176));
    assert_eq!(result.total_taxable_gain.round_dp(2), dec!(97.60)); // ≈ 97.59 €
    assert_eq!(result.total_tax_due.round_dp(2), dec!(25.74)); // ≈ 25.79 €
    assert_eq!(engine.buckets.allowance_used.round_dp(2), dec!(1_000.0)); // Allowance was used up
    assert_eq!(engine.buckets.general_loss_pot.round_dp(2), dec!(0.0)); // Loss pot was used up
}
```

### Python Example
The same end-to-end example is available in Python. You can find the implementation in [`example.py`](example.py).

## Asset Classes

| Asset Class | Teilfreistellung | Tax Treatment |
|-------------|------------------|---------------|
| `Stock` | 0% | Capital gains tax, separate loss bucket |
| `EtfEquity` | 30% | Capital gains tax + Vorabpauschale |
| `EtfMixed` | 15% | Capital gains tax + Vorabpauschale |
| `EtfBond` | 0% | Capital gains tax + Vorabpauschale |
| `Crypto` | 0% | Personal income tax, tax-free after 1 year |
| `GoldEtc` | 0% | Personal income tax, tax-free after 1 year |

## Loss Buckets (Verlusttöpfe)

The engine automatically tracks three separate loss buckets as required by German tax law (§ 20 Abs. 6 EStG):

1. **Stock Loss Pot** (Aktienverlusttopf) - Can **only** offset stock gains (Satz 4 restriction)
2. **General Loss Pot** (Sonstiger Verlusttopf) - Can offset **any** capital gains including stocks
3. **Private Disposal Loss Pot** - For crypto/gold (with Auslieferungsschein) held < 1 year (§ 23 EStG)

Loss buckets persist across years (until used), while the allowance resets annually.

## Legal Disclaimer

This library is provided for educational and informational purposes only. It is not tax advice. Tax laws are complex and subject to change. Always consult a qualified tax advisor for your specific situation.

## License

MIT
