from german_portfolio_tax import Portfolio, GermanTaxEngine, TaxLot, AssetClass, TaxConfig, YearPrices
from datetime import date


def main():
    # 1. Initialize Portfolio and Engine with specific TaxConfig
    # Matching Rust: TaxConfig { basiszins: dec!(0.0255), allowance_limit: dec!(1_000.0), church_tax_rate: dec!(0.0), ..Default::default() }
    config = TaxConfig(basiszins=0.0255, allowance_limit=1000.0, church_tax_rate=0.0)
    engine = GermanTaxEngine(config)
    portfolio = Portfolio()

    # Initial state: General loss pot is 0
    assert engine.buckets.general_loss_pot == 0.0

    # =====================================================================
    # Jan 1, 2023: Buy 100 ETF shares @ 50 € + 10 € fees
    # =====================================================================
    portfolio.add_lot(
        "ETF",
        TaxLot(
            AssetClass.EtfEquity,
            date(2023, 1, 1),
            100.0,
            50.0,
            10.0,
        ),
    )
    # Total acquisition cost: 100 × 50 + 10 = 5_010 €

    # =====================================================================
    # Jun 1, 2023: Buy 50 more shares @ 60 € + 5 € fees
    # =====================================================================
    portfolio.add_lot(
        "ETF",
        TaxLot(
            AssetClass.EtfEquity,
            date(2023, 6, 1),
            50.0,
            60.0,
            5.0,
        ),
    )
    # Total acquisition cost: 50 × 60 + 5 = 3_005 €
    # → Total holding on Dec 31, 2023: 150 shares, total cost 8_015 €

    # =====================================================================
    # Year-end 2023: Personal income tax calculation
    # =====================================================================
    personal_income_tax = portfolio.run_year_end_personal_income(engine)
    assert round(personal_income_tax, 2) == 0.0

    # =====================================================================
    # Reset the year -> allowance (Sparerpauschbetrag) and gains from private disposal transactions are reset to 0
    # =====================================================================
    engine.reset_year()

    # =====================================================================
    # Start of year 2024: Vorabpauschale (VAP) calculation for the year 2023
    # =====================================================================
    # Note: start price 50.0 for first lot, end price 70.0 for both
    prices_2023 = {"ETF": YearPrices(start=50.0, end=70.0)}

    vap_tax = portfolio.run_year_end_vap_with_prices(engine, 2023, prices_2023)

    # Expected: total VAP covered by allowance, so tax is 0
    assert round(vap_tax, 2) == 0.0
    # Expected allowance used: 84.34
    assert round(engine.buckets.allowance_used, 2) == 84.34

    # =====================================================================
    # Apr 1, 2024: Sell 60 shares at a loss @ 40 € + 2 € fees
    # =====================================================================
    loss_result = portfolio.sell(engine, "ETF", 60.0, 40.0, date(2024, 4, 1), 2.0)

    # Expected capital gain: -608.00
    assert round(loss_result.total_capital_gain, 2) == -608.00
    # Expected general loss pot: 463.08 (after Teilfreistellung and VAP adjustment)
    assert round(engine.buckets.general_loss_pot, 2) == 463.08

    # =====================================================================
    # Nov 1, 2024: Sell the whole portfolio (remaining 90 shares) at 80 € + 15 € fees
    # =====================================================================
    result = portfolio.sell(engine, "ETF", 90.0, 80.0, date(2024, 11, 1), 15.0)

    # Expected Gross Gain: 2176.00
    assert round(result.total_capital_gain, 2) == 2176.00
    # Expected Taxable Gain: 97.60
    assert round(result.total_taxable_gain, 2) == 97.60
    # Expected Total Tax Due: 25.74
    assert round(result.total_tax_due, 2) == 25.74
    # Expected Allowance: 1000.00 (fully used)
    assert round(engine.buckets.allowance_used, 2) == 1000.00
    # Expected Loss Pot: 0.00 (fully consumed)
    assert round(engine.buckets.general_loss_pot, 2) == 0.00

    print("✅ README example assertions passed!")


if __name__ == "__main__":
    main()
