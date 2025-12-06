#[cfg(test)]
mod tests {
    use crate::*;
    use rust_decimal_macros::dec;

    // ========================================================================
    // Engine tests
    // ========================================================================

    #[test]
    fn test_total_tax_factor_defaults() {
        // Reference: https://de.wikipedia.org/wiki/Vorabpauschale
        // Total factor varies by church tax rate:
        // - 0% church tax: 0.263750
        // - 8% church tax (BY/BW): 0.278186
        // - 9% church tax: 0.279951

        let scenarios = [
            (dec!(0.00), dec!(0.263750)),
            (dec!(0.08), dec!(0.278186)),
            (dec!(0.09), dec!(0.279951)),
        ];

        for (church_tax_rate, expected) in scenarios {
            let _config = TaxConfig {
                church_tax_rate,
                ..Default::default()
            };

            // Access private method via public sale calculation
            // We test indirectly by verifying tax amounts
            let lot = TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                dec!(1.0),
                dec!(0.0),
                dec!(0.0),
            );

            // With 1000 EUR allowance already used, a 1000 EUR gain should be fully taxed
            let mut engine_full = GermanTaxEngine::new(TaxConfig {
                church_tax_rate,
                allowance_limit: dec!(0), // No allowance
                ..Default::default()
            });

            let result = engine_full.calculate_tax_on_sale(
                &lot,
                dec!(1000.0), // 1000 EUR gain
                NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                dec!(0),
            );

            // Tax should be: 1000 * expected_factor
            let expected_tax = dec!(1000.0) * expected;
            assert!(
                (result.tax_due - expected_tax).abs() < dec!(0.01),
                "Mismatch for church tax rate {}: got {} expected {}",
                church_tax_rate,
                result.tax_due,
                expected_tax
            );
        }
    }

    #[test]
    fn test_teilfreistellung_rates() {
        // Test that Teilfreistellung is applied correctly for different asset classes
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0), // No allowance to see full effect
            church_tax_rate: dec!(0), // Simplify calculation
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // EtfEquity: 30% exempt, so 70% taxable
        let lot_equity = TaxLot::new(
            AssetClass::EtfEquity,
            date_acquired,
            dec!(1.0),
            dec!(0.0),
            dec!(0.0),
        );
        let result = engine.calculate_tax_on_sale(&lot_equity, dec!(1000.0), sale_date, dec!(0));
        // 1000 * 0.70 * 0.26375 = 184.625
        assert!(
            (result.taxable_gain - dec!(700.0)).abs() < dec!(0.01),
            "EtfEquity taxable gain should be 700, got {}",
            result.taxable_gain
        );

        // Reset engine for next test
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        // EtfMixed: 15% exempt, so 85% taxable
        let lot_mixed = TaxLot::new(
            AssetClass::EtfMixed,
            date_acquired,
            dec!(1.0),
            dec!(0.0),
            dec!(0.0),
        );
        let result = engine.calculate_tax_on_sale(&lot_mixed, dec!(1000.0), sale_date, dec!(0));
        assert!(
            (result.taxable_gain - dec!(850.0)).abs() < dec!(0.01),
            "EtfMixed taxable gain should be 850, got {}",
            result.taxable_gain
        );

        // Reset engine
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        // Stock: 0% exempt, 100% taxable
        let lot_stock = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(0.0),
            dec!(0.0),
        );
        let result = engine.calculate_tax_on_sale(&lot_stock, dec!(1000.0), sale_date, dec!(0));
        assert!(
            (result.taxable_gain - dec!(1000.0)).abs() < dec!(0.01),
            "Stock taxable gain should be 1000, got {}",
            result.taxable_gain
        );
    }

    #[test]
    fn test_sparerpauschbetrag() {
        // Test that the allowance (Sparerpauschbetrag) is applied correctly
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(1000),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // First sale: 500 EUR gain (fully covered by allowance)
        let lot1 = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(500.0),
            dec!(0.0),
        );
        let result1 = engine.calculate_tax_on_sale(&lot1, dec!(1000.0), sale_date, dec!(0));
        assert_eq!(result1.tax_due, dec!(0), "First 500 EUR should be tax-free");
        assert_eq!(engine.buckets().allowance_used, dec!(500));

        // Second sale: 700 EUR gain (500 covered, 200 taxable)
        let lot2 = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(300.0),
            dec!(0.0),
        );
        let result2 = engine.calculate_tax_on_sale(&lot2, dec!(1000.0), sale_date, dec!(0));
        // 200 EUR taxable at 26.375%
        let expected_tax = dec!(200) * dec!(0.26375);
        assert!(
            (result2.tax_due - expected_tax).abs() < dec!(0.01),
            "Expected {} tax, got {}",
            expected_tax,
            result2.tax_due
        );
        assert_eq!(engine.buckets().allowance_used, dec!(1000));
    }

    #[test]
    fn test_loss_bucket_offsetting() {
        // Test that losses are properly tracked and offset against gains
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0), // No allowance
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // First: realize a loss of 500 EUR
        let lot_loss = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(1000.0),
            dec!(0.0),
        );
        let result_loss = engine.calculate_tax_on_sale(&lot_loss, dec!(500.0), sale_date, dec!(0));
        assert_eq!(result_loss.tax_due, dec!(0));
        assert_eq!(engine.buckets().stock_loss_pot, dec!(500));

        // Second: realize a gain of 300 EUR (should be offset)
        let lot_gain = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(700.0),
            dec!(0.0),
        );
        let result_gain = engine.calculate_tax_on_sale(&lot_gain, dec!(1000.0), sale_date, dec!(0));
        assert_eq!(
            result_gain.tax_due,
            dec!(0),
            "Gain should be fully offset by loss pot"
        );
        assert_eq!(
            engine.buckets().stock_loss_pot,
            dec!(200),
            "200 EUR should remain in loss pot"
        );
    }

    #[test]
    fn test_crypto_tax_free_after_one_year() {
        // Crypto held > 1 year should be tax-free (§ 23 EStG)
        let mut engine = GermanTaxEngine::with_defaults();

        let date_acquired = NaiveDate::from_ymd_opt(2022, 1, 1).unwrap();
        let sale_date_taxable = NaiveDate::from_ymd_opt(2022, 12, 31).unwrap(); // < 1 year
        let sale_date_tax_free = NaiveDate::from_ymd_opt(2023, 1, 2).unwrap(); // > 1 year

        let lot = TaxLot::new(
            AssetClass::Crypto,
            date_acquired,
            dec!(1.0),
            dec!(100.0),
            dec!(0.0),
        );

        // Sale within 1 year: taxable (tracked for year-end)
        let result_taxable =
            engine.calculate_tax_on_sale(&lot, dec!(200.0), sale_date_taxable, dec!(0));
        assert!(!result_taxable.is_tax_free);
        assert_eq!(result_taxable.tax_due, dec!(0)); // Tax calculated at year-end

        // Reset for clean test
        let mut engine = GermanTaxEngine::with_defaults();

        // Sale after 1 year: tax-free
        let result_free =
            engine.calculate_tax_on_sale(&lot, dec!(200.0), sale_date_tax_free, dec!(0));
        assert!(result_free.is_tax_free);
        assert_eq!(result_free.tax_due, dec!(0));
    }

    #[test]
    fn test_vap_calculation() {
        // Test Vorabpauschale calculation
        // Reference: https://www.bvi.de/faq/faq-vorabpauschale/
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(0.0255), // 2.55%
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let lot = TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
            dec!(1.0),
            dec!(100.0),
            dec!(0.0),
        );

        let prices_start = vec![dec!(100.0)];
        let prices_end = vec![dec!(105.0)];

        // Base VAP = 100 * 0.7 * 0.0255 = 1.785
        // Capped at unrealized gain of 5.0 -> 1.785
        // After 30% Teilfreistellung: 1.785 * 0.7 = 1.2495
        // Tax: 1.2495 * 0.26375 = 0.3293...

        let mut lots = vec![lot];
        let _vap_tax = engine.process_year_end_vap(&mut lots, 2023, &prices_start, &prices_end);

        assert!(
            (lots[0].accumulated_vap_base - dec!(1.785)).abs() < dec!(0.001),
            "VAP base should be 1.785, got {}",
            lots[0].accumulated_vap_base
        );
    }

    #[test]
    fn test_vap_deduction_on_sale() {
        // Test that accumulated VAP is deducted from gain when selling
        // Reference: https://www.bvi.de/faq/faq-vorabpauschale/
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(0.0255),
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        // Create lot with pre-existing VAP base
        let mut lot = TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
            dec!(1.0),
            dec!(100.0),
            dec!(0.0),
        );
        lot.accumulated_vap_base = dec!(1.785);

        // Sell at 107 EUR
        let result = engine.calculate_tax_on_sale(
            &lot,
            dec!(107.0),
            NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
            dec!(0),
        );

        // Capital gain: 107 - 100 = 7.0
        assert_eq!(result.capital_gain, dec!(7.0));

        // Adjusted gain: 7.0 - 1.785 = 5.215
        // After 30% Teilfreistellung: 5.215 * 0.7 = 3.6505
        assert!(
            (result.taxable_gain - dec!(3.6505)).abs() < dec!(0.001),
            "Taxable gain should be ~3.65, got {}",
            result.taxable_gain
        );
    }

    #[test]
    fn test_year_reset() {
        let mut engine = GermanTaxEngine::with_defaults();

        // Use some allowance
        engine.buckets_mut().allowance_used = dec!(500);
        engine.buckets_mut().personal_income_gains_year_end = dec!(1000);

        // Reset year
        engine.reset_year();

        assert_eq!(engine.buckets().allowance_used, dec!(0));
        assert_eq!(engine.buckets().personal_income_gains_year_end, dec!(0));

        // Loss pots should NOT be reset
        engine.buckets_mut().stock_loss_pot = dec!(200);
        engine.buckets_mut().general_loss_pot = dec!(300);
        engine.buckets_mut().private_disposal_loss_pot = dec!(400);
        engine.reset_year();
        assert_eq!(
            engine.buckets().stock_loss_pot,
            dec!(200),
            "Stock loss pot should persist across years"
        );
        assert_eq!(
            engine.buckets().general_loss_pot,
            dec!(300),
            "General loss pot should persist across years"
        );
        assert_eq!(
            engine.buckets().private_disposal_loss_pot,
            dec!(400),
            "Private disposal loss pot should persist across years"
        );
    }

    #[test]
    fn test_personal_income_tax_year_end() {
        // Test personal income tax calculation for crypto gains
        let mut engine = GermanTaxEngine::new(TaxConfig {
            tax_free_income_limit: dec!(1000),
            personal_income_tax_rate: dec!(0.42),
            soli_surcharge: dec!(0.055),
            church_tax_rate: dec!(0),
            allowance_limit: dec!(0), // No allowance to test raw tax calculation
            ..Default::default()
        });

        // Accumulate gains above the limit
        engine.buckets_mut().personal_income_gains_year_end = dec!(1500);

        let tax = engine.process_year_end_personal_income();

        // 1500 * 0.42 = 630 (EST)
        // 630 * 0.055 = 34.65 (Soli)
        // Total: 664.65
        let expected = dec!(1500) * dec!(0.42) * (dec!(1) + dec!(0.055));
        assert!(
            (tax - expected).abs() < dec!(0.01),
            "Expected {} tax, got {}",
            expected,
            tax
        );
    }

    #[test]
    fn test_personal_income_below_limit() {
        // Test that gains below the limit are tax-free
        let mut engine = GermanTaxEngine::new(TaxConfig {
            tax_free_income_limit: dec!(1000),
            ..Default::default()
        });

        engine.buckets_mut().personal_income_gains_year_end = dec!(999);

        let tax = engine.process_year_end_personal_income();
        assert_eq!(tax, dec!(0), "Gains below limit should be tax-free");
    }

    #[test]
    fn test_vap_negative_cap() {
        // VAP is capped at 0 when the fund's price drops over the year
        // No tax should be due on negative appreciation
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(0.0255),
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let lot = TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
            dec!(100.0), // 100 shares
            dec!(100.0), // 100 EUR per share
            dec!(0.0),
        );

        // Price dropped from 100 to 90
        let prices_start = vec![dec!(100.0)];
        let prices_end = vec![dec!(90.0)];

        let mut lots = vec![lot];
        let vap_tax = engine.process_year_end_vap(&mut lots, 2023, &prices_start, &prices_end);

        assert_eq!(vap_tax, dec!(0), "VAP tax should be 0 when price drops");
        assert_eq!(
            lots[0].accumulated_vap_base,
            dec!(0),
            "VAP base should be 0 when price drops"
        );
    }

    #[test]
    fn test_vap_capped_at_appreciation() {
        // VAP is capped at actual appreciation when it's lower than the Basisertrag
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(0.0255),
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let lot = TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
            dec!(1.0),
            dec!(100.0),
            dec!(0.0),
        );

        // Very small appreciation: only 0.50 EUR
        // Basisertrag would be: 100 * 0.7 * 0.0255 = 1.785
        // But appreciation is only 0.50, so VAP should be capped at 0.50
        let prices_start = vec![dec!(100.0)];
        let prices_end = vec![dec!(100.5)];

        let mut lots = vec![lot];
        let _vap_tax = engine.process_year_end_vap(&mut lots, 2023, &prices_start, &prices_end);

        assert_eq!(
            lots[0].accumulated_vap_base,
            dec!(0.5),
            "VAP base should be capped at actual appreciation (0.50), got {}",
            lots[0].accumulated_vap_base
        );
    }

    #[test]
    fn test_stock_loss_does_not_offset_etf_gain() {
        // The "Aktienverlust Trap": Stock losses can ONLY offset stock gains
        // They cannot be used to offset ETF or other capital gains
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // First: realize a stock loss of 500 EUR
        let stock_lot = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(1000.0),
            dec!(0.0),
        );
        let _ = engine.calculate_tax_on_sale(&stock_lot, dec!(500.0), sale_date, dec!(0));
        assert_eq!(
            engine.buckets().stock_loss_pot,
            dec!(500),
            "Stock loss should go to stock loss pot"
        );

        // Second: realize an ETF gain of 1000 EUR
        // This should NOT be offset by the stock loss!
        let etf_lot = TaxLot::new(
            AssetClass::EtfEquity,
            date_acquired,
            dec!(1.0),
            dec!(0.0),
            dec!(0.0),
        );
        let result = engine.calculate_tax_on_sale(&etf_lot, dec!(1000.0), sale_date, dec!(0));

        // ETF gain: 1000 * 0.7 (Teilfreistellung) = 700 taxable
        // Stock loss pot should be UNCHANGED (not used for ETF)
        assert_eq!(
            engine.buckets().stock_loss_pot,
            dec!(500),
            "Stock loss pot should NOT be used for ETF gains"
        );
        assert!(
            (result.taxable_gain - dec!(700.0)).abs() < dec!(0.01),
            "ETF taxable gain should be 700 (full, not offset), got {}",
            result.taxable_gain
        );
    }

    #[test]
    fn test_etf_loss_goes_to_general_pot() {
        // ETF losses go to the general loss pot (with Teilfreistellung applied)
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // Realize an ETF loss of 500 EUR
        let etf_lot = TaxLot::new(
            AssetClass::EtfEquity,
            date_acquired,
            dec!(1.0),
            dec!(1000.0),
            dec!(0.0),
        );
        let result = engine.calculate_tax_on_sale(&etf_lot, dec!(500.0), sale_date, dec!(0));

        assert_eq!(result.tax_due, dec!(0));
        // Loss after 30% Teilfreistellung: 500 * 0.7 = 350
        assert_eq!(
            engine.buckets().general_loss_pot,
            dec!(350),
            "ETF loss (after Teilfreistellung) should go to general loss pot"
        );
        // Stock loss pot should be untouched
        assert_eq!(engine.buckets().stock_loss_pot, dec!(0));
    }

    #[test]
    fn test_general_loss_can_offset_stock_gain() {
        // § 20 Abs. 6 EStG: General losses (ETF etc.) CAN offset stock gains
        // This is the asymmetry - stock losses are restricted, general losses are not
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // First: realize an ETF loss of 500 EUR (goes to general loss pot)
        // After 30% Teilfreistellung: 500 * 0.7 = 350
        let etf_lot = TaxLot::new(
            AssetClass::EtfEquity,
            date_acquired,
            dec!(1.0),
            dec!(1000.0),
            dec!(0.0),
        );
        engine.calculate_tax_on_sale(&etf_lot, dec!(500.0), sale_date, dec!(0));
        assert_eq!(engine.buckets().general_loss_pot, dec!(350));

        // Second: realize a stock gain of 200 EUR
        // This SHOULD be offset by the general loss pot
        let stock_lot = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(800.0),
            dec!(0.0),
        );
        let result = engine.calculate_tax_on_sale(&stock_lot, dec!(1000.0), sale_date, dec!(0));

        assert_eq!(
            result.tax_due,
            dec!(0),
            "Stock gain should be offset by ETF loss"
        );
        assert_eq!(
            engine.buckets().general_loss_pot,
            dec!(150),
            "General loss pot should have 150 remaining (350 - 200)"
        );
    }

    #[test]
    fn test_stock_gain_uses_both_pots() {
        // Stock gains first use stock loss pot, then general loss pot
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // Build up losses: 100 in stock pot, 200 in general pot
        engine.buckets_mut().stock_loss_pot = dec!(100);
        engine.buckets_mut().general_loss_pot = dec!(200);

        // Realize a stock gain of 250 EUR
        // Should use: 100 from stock pot + 150 from general pot
        let stock_lot = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(750.0),
            dec!(0.0),
        );
        let result = engine.calculate_tax_on_sale(&stock_lot, dec!(1000.0), sale_date, dec!(0));

        assert_eq!(result.tax_due, dec!(0), "250 gain should be fully offset");
        assert_eq!(
            engine.buckets().stock_loss_pot,
            dec!(0),
            "Stock loss pot should be emptied first"
        );
        assert_eq!(
            engine.buckets().general_loss_pot,
            dec!(50),
            "General loss pot should have 50 remaining (200 - 150)"
        );
    }

    #[test]
    fn test_etf_gain_cannot_use_stock_loss_pot() {
        // ETF gains can only use general loss pot, NOT stock loss pot
        // (Stock losses are restricted to stock gains by § 20 Abs. 6 Satz 4)
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // Set up: 500 in stock loss pot, 0 in general pot
        engine.buckets_mut().stock_loss_pot = dec!(500);
        engine.buckets_mut().general_loss_pot = dec!(0);

        // Realize an ETF gain of 1000 EUR (700 taxable after Teilfreistellung)
        let etf_lot = TaxLot::new(
            AssetClass::EtfEquity,
            date_acquired,
            dec!(1.0),
            dec!(0.0),
            dec!(0.0),
        );
        let result = engine.calculate_tax_on_sale(&etf_lot, dec!(1000.0), sale_date, dec!(0));

        // Stock loss pot should be UNCHANGED (cannot be used for ETF)
        assert_eq!(
            engine.buckets().stock_loss_pot,
            dec!(500),
            "Stock loss pot should NOT be used for ETF gains"
        );
        // Full 700 EUR should be taxable
        assert!(
            (result.taxable_gain - dec!(700.0)).abs() < dec!(0.01),
            "ETF gain should be fully taxable (not offset by stock losses)"
        );
    }

    #[test]
    fn test_vap_pro_rata_partial_year() {
        // VAP is calculated pro-rata for lots acquired during the year
        // e.g., lot acquired in October = 3 months held (Oct, Nov, Dec)
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(0.0255),
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        // Lot acquired October 1st (3 months in 2023)
        let lot = TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 10, 1).unwrap(),
            dec!(1.0),
            dec!(100.0),
            dec!(0.0),
        );

        let prices_start = vec![dec!(100.0)];
        let prices_end = vec![dec!(110.0)]; // 10 EUR gain

        let mut lots = vec![lot];
        let _vap_tax = engine.process_year_end_vap(&mut lots, 2023, &prices_start, &prices_end);

        // Full year VAP base = 100 * 0.7 * 0.0255 = 1.785
        // Pro-rata (3/12 months) = 1.785 * 3/12 = 0.44625
        // Capped at appreciation (10.0) -> 0.44625
        assert!(
            (lots[0].accumulated_vap_base - dec!(0.44625)).abs() < dec!(0.001),
            "VAP base for 3 months should be ~0.446, got {}",
            lots[0].accumulated_vap_base
        );
    }

    #[test]
    fn test_vap_pro_rata_mid_month_acquisition() {
        // Acquisition mid-month still counts the full month
        // e.g., acquired Dec 15 = 1 month held
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(0.0255),
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        // Lot acquired December 15th (1 month in 2023)
        let lot = TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 12, 15).unwrap(),
            dec!(1.0),
            dec!(100.0),
            dec!(0.0),
        );

        let prices_start = vec![dec!(100.0)];
        let prices_end = vec![dec!(110.0)];

        let mut lots = vec![lot];
        let _vap_tax = engine.process_year_end_vap(&mut lots, 2023, &prices_start, &prices_end);

        // Full year VAP base = 100 * 0.7 * 0.0255 = 1.785
        // Pro-rata (1/12 month) = 1.785 * 1/12 = 0.14875
        assert!(
            (lots[0].accumulated_vap_base - dec!(0.14875)).abs() < dec!(0.001),
            "VAP base for 1 month should be ~0.149, got {}",
            lots[0].accumulated_vap_base
        );
    }

    #[test]
    fn test_acquisition_fees_reduce_gain() {
        // Acquisition fees increase cost basis, reducing taxable gain
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // Stock bought at 100 EUR with 10 EUR acquisition fees
        let lot = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(100.0),
            dec!(10.0),
        );

        // Sell at 150 EUR
        // Capital gain = 150 - (100 + 10) = 40 EUR
        let result = engine.calculate_tax_on_sale(&lot, dec!(150.0), sale_date, dec!(0));

        assert_eq!(
            result.capital_gain,
            dec!(40.0),
            "Capital gain should be 40 (150 - 100 - 10 fees)"
        );
    }

    #[test]
    fn test_sale_fees_reduce_gain() {
        // Sale fees also reduce taxable gain
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // Stock bought at 100 EUR, no acquisition fees
        let lot = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(100.0),
            dec!(0.0),
        );

        // Sell at 150 EUR with 10 EUR sale fees
        // Capital gain = 150 - 100 - 10 = 40 EUR
        let result = engine.calculate_tax_on_sale(&lot, dec!(150.0), sale_date, dec!(10.0));

        assert_eq!(
            result.capital_gain,
            dec!(40.0),
            "Capital gain should be 40 (150 - 100 - 10 sale fees)"
        );
    }

    #[test]
    fn test_both_fees_reduce_gain() {
        // Both acquisition and sale fees reduce the taxable gain
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // Stock bought at 100 EUR with 5 EUR acquisition fees
        let lot = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(100.0),
            dec!(5.0),
        );

        // Sell at 150 EUR with 5 EUR sale fees
        // Capital gain = 150 - (100 + 5 + 5) = 40 EUR
        let result = engine.calculate_tax_on_sale(&lot, dec!(150.0), sale_date, dec!(5.0));

        assert_eq!(
            result.capital_gain,
            dec!(40.0),
            "Capital gain should be 40 (150 - 100 - 5 acq - 5 sale)"
        );
    }

    #[test]
    fn test_fees_can_create_loss() {
        // High fees can turn a nominal gain into a loss
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let date_acquired = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let sale_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        // Stock bought at 100 EUR with 20 EUR acquisition fees
        let lot = TaxLot::new(
            AssetClass::Stock,
            date_acquired,
            dec!(1.0),
            dec!(100.0),
            dec!(20.0),
        );

        // Sell at 110 EUR with 20 EUR sale fees
        // Capital gain = 110 - (100 + 20 + 20) = -30 EUR (a loss!)
        let result = engine.calculate_tax_on_sale(&lot, dec!(110.0), sale_date, dec!(20.0));

        assert_eq!(
            result.capital_gain,
            dec!(-30.0),
            "Fees should create a loss of 30 EUR"
        );
        assert_eq!(result.tax_due, dec!(0), "No tax on losses");
        assert_eq!(
            engine.buckets().stock_loss_pot,
            dec!(30),
            "Loss should be added to loss pot"
        );
    }

    #[test]
    fn test_vap_zero_when_basiszins_zero() {
        // When Basiszins is zero, no VAP should be calculated
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(0),
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let lot = TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
            dec!(100.0),
            dec!(100.0),
            dec!(0.0),
        );

        // Even with positive appreciation, VAP should be 0
        let prices_start = vec![dec!(100.0)];
        let prices_end = vec![dec!(120.0)];

        let mut lots = vec![lot];
        let vap_tax = engine.process_year_end_vap(&mut lots, 2023, &prices_start, &prices_end);

        assert_eq!(vap_tax, dec!(0), "VAP tax should be 0 when basiszins is 0");
        assert_eq!(
            lots[0].accumulated_vap_base,
            dec!(0),
            "VAP base should be 0 when basiszins is 0"
        );
    }

    #[test]
    fn test_vap_zero_when_basiszins_negative() {
        // When Basiszins is negative (as in 2021), no VAP should be calculated
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(-0.0045), // -0.45% as in 2021
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        let lot = TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2021, 1, 1).unwrap(),
            dec!(100.0),
            dec!(100.0),
            dec!(0.0),
        );

        // Even with positive appreciation, VAP should be 0
        let prices_start = vec![dec!(100.0)];
        let prices_end = vec![dec!(150.0)];

        let mut lots = vec![lot];
        let vap_tax = engine.process_year_end_vap(&mut lots, 2021, &prices_start, &prices_end);

        assert_eq!(
            vap_tax,
            dec!(0),
            "VAP tax should be 0 when basiszins is negative"
        );
        assert_eq!(
            lots[0].accumulated_vap_base,
            dec!(0),
            "VAP base should be 0 when basiszins is negative"
        );
    }

    // ========================================================================
    // TaxLot::split() Tests
    // ========================================================================

    #[test]
    fn test_lot_split_proportional_allocation() {
        // Create a lot with 100 shares, 20 EUR fees, and 5 EUR VAP
        let mut lot = TaxLot::new(
            AssetClass::Stock,
            NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
            dec!(100),
            dec!(50.0),
            dec!(20.0),
        );
        lot.accumulated_vap_base = dec!(5.0);

        // Split 30 shares (30% of the lot)
        let (sold, remaining) = lot.split(dec!(30));

        // Sold portion should have 30% of everything
        assert_eq!(sold.quantity, dec!(30));
        assert_eq!(sold.acquisition_price, dec!(50.0)); // Price per share unchanged
        assert_eq!(sold.acquisition_fees, dec!(6.0)); // 30% of 20 EUR
        assert_eq!(sold.accumulated_vap_base, dec!(1.5)); // 30% of 5 EUR

        // Remaining portion should have 70% of everything
        assert_eq!(remaining.quantity, dec!(70));
        assert_eq!(remaining.acquisition_price, dec!(50.0));
        assert_eq!(remaining.acquisition_fees, dec!(14.0)); // 70% of 20 EUR
        assert_eq!(remaining.accumulated_vap_base, dec!(3.5)); // 70% of 5 EUR

        // Both should preserve asset class and date
        assert_eq!(sold.asset_class, AssetClass::Stock);
        assert_eq!(remaining.asset_class, AssetClass::Stock);
        assert_eq!(sold.date_acquired, lot.date_acquired);
        assert_eq!(remaining.date_acquired, lot.date_acquired);
    }

    #[test]
    fn test_lot_split_entire_quantity() {
        let lot = TaxLot::new(
            AssetClass::EtfEquity,
            NaiveDate::from_ymd_opt(2023, 6, 15).unwrap(),
            dec!(50),
            dec!(100.0),
            dec!(10.0),
        );

        // Split the entire quantity
        let (sold, remaining) = lot.split(dec!(50));

        assert_eq!(sold.quantity, dec!(50));
        assert_eq!(sold.acquisition_fees, dec!(10.0));
        assert_eq!(remaining.quantity, dec!(0));
        assert_eq!(remaining.acquisition_fees, dec!(0));
    }

    #[test]
    #[should_panic(expected = "Split quantity must be positive")]
    fn test_lot_split_zero_panics() {
        let lot = TaxLot::new(
            AssetClass::Stock,
            NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
            dec!(100),
            dec!(50.0),
            dec!(0.0),
        );
        let _ = lot.split(dec!(0));
    }

    #[test]
    #[should_panic(expected = "Cannot split more than available")]
    fn test_lot_split_exceeds_quantity_panics() {
        let lot = TaxLot::new(
            AssetClass::Stock,
            NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
            dec!(100),
            dec!(50.0),
            dec!(0.0),
        );
        let _ = lot.split(dec!(150));
    }

    // ========================================================================
    // Portfolio Tests
    // ========================================================================

    #[test]
    fn test_portfolio_add_and_quantity() {
        let mut portfolio = Portfolio::new();

        portfolio.add_lot(
            "AAPL",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                dec!(50),
                dec!(150.0),
                dec!(10.0),
            ),
        );

        portfolio.add_lot(
            "AAPL",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(),
                dec!(30),
                dec!(170.0),
                dec!(5.0),
            ),
        );

        assert_eq!(portfolio.quantity_held("AAPL"), Some(dec!(80)));
        assert_eq!(portfolio.quantity_held("MSFT"), None); // Not in portfolio
    }

    #[test]
    fn test_portfolio_fifo_ordering() {
        let mut portfolio = Portfolio::new();
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        // Add two lots at different prices
        // Lot 1: 50 shares at 100 EUR (older, should be sold first)
        portfolio.add_lot(
            "TEST",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                dec!(50),
                dec!(100.0),
                dec!(0.0),
            ),
        );

        // Lot 2: 50 shares at 150 EUR (newer)
        portfolio.add_lot(
            "TEST",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(),
                dec!(50),
                dec!(150.0),
                dec!(0.0),
            ),
        );

        // Sell 50 shares at 200 EUR - should use the older lot (100 EUR cost)
        let result = portfolio
            .sell(
                &mut engine,
                "TEST",
                dec!(50),
                dec!(200.0),
                NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                dec!(0.0),
            )
            .unwrap();

        // Gain should be based on older lot: 50 * (200 - 100) = 5000
        assert_eq!(result.total_capital_gain, dec!(5000));
        assert_eq!(result.lots_consumed, 1);
        assert_eq!(portfolio.quantity_held("TEST"), Some(dec!(50))); // 50 remaining
    }

    #[test]
    fn test_portfolio_partial_lot_sale() {
        let mut portfolio = Portfolio::new();
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        // Add a single lot with 100 shares
        portfolio.add_lot(
            "TEST",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                dec!(100),
                dec!(50.0),
                dec!(10.0), // 10 EUR fees
            ),
        );

        // Sell only 40 shares
        let result = portfolio
            .sell(
                &mut engine,
                "TEST",
                dec!(40),
                dec!(75.0),
                NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                dec!(5.0), // 5 EUR sale fees
            )
            .unwrap();

        // Gain: 40 * 75 - 40 * 50 - 4 EUR (40% of acquisition fees) - 5 EUR sale fees
        // = 3000 - 2000 - 4 - 5 = 991 EUR
        assert_eq!(result.total_capital_gain, dec!(991));
        assert_eq!(result.lots_consumed, 1);

        // 60 shares should remain
        assert_eq!(portfolio.quantity_held("TEST"), Some(dec!(60)));

        // Remaining lot should have 60% of original fees (6 EUR)
        let remaining_lots = portfolio.get_lots("TEST").unwrap();
        assert_eq!(remaining_lots.len(), 1);
        assert_eq!(remaining_lots[0].acquisition_fees, dec!(6));
    }

    #[test]
    fn test_portfolio_multi_lot_sale() {
        let mut portfolio = Portfolio::new();
        let mut engine = GermanTaxEngine::new(TaxConfig {
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        // Add three lots
        portfolio.add_lot(
            "TEST",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                dec!(50),
                dec!(80.0),
                dec!(0.0),
            ),
        );
        portfolio.add_lot(
            "TEST",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 3, 1).unwrap(),
                dec!(30),
                dec!(90.0),
                dec!(0.0),
            ),
        );
        portfolio.add_lot(
            "TEST",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(),
                dec!(20),
                dec!(100.0),
                dec!(0.0),
            ),
        );

        // Sell 60 shares - consumes first lot (50) + partial second (10)
        let result = portfolio
            .sell(
                &mut engine,
                "TEST",
                dec!(60),
                dec!(120.0),
                NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
                dec!(0.0),
            )
            .unwrap();

        // Gain from lot 1: 50 * (120 - 80) = 2000
        // Gain from lot 2 (10 shares): 10 * (120 - 90) = 300
        // Total: 2300
        assert_eq!(result.total_capital_gain, dec!(2300));
        assert_eq!(result.lots_consumed, 2);

        // Remaining: 20 from lot 2 + 20 from lot 3 = 40
        assert_eq!(portfolio.quantity_held("TEST"), Some(dec!(40)));

        // Check remaining lots
        let remaining_lots = portfolio.get_lots("TEST").unwrap();
        assert_eq!(remaining_lots.len(), 2);
        assert_eq!(remaining_lots[0].quantity, dec!(20)); // Remaining from lot 2
        assert_eq!(remaining_lots[1].quantity, dec!(20)); // All of lot 3
    }

    #[test]
    fn test_portfolio_sell_all_removes_asset() {
        let mut portfolio = Portfolio::new();
        let mut engine = GermanTaxEngine::with_defaults();

        portfolio.add_lot(
            "TEST",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                dec!(50),
                dec!(100.0),
                dec!(0.0),
            ),
        );

        // Sell all shares
        let _ = portfolio.sell(
            &mut engine,
            "TEST",
            dec!(50),
            dec!(150.0),
            NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            dec!(0.0),
        );

        // Asset should be removed from portfolio
        assert!(portfolio.get_lots("TEST").is_none());
        assert_eq!(portfolio.quantity_held("TEST"), None);
    }

    #[test]
    fn test_portfolio_sell_asset_not_found() {
        let mut portfolio = Portfolio::new();
        let mut engine = GermanTaxEngine::with_defaults();

        let result = portfolio.sell(
            &mut engine,
            "NONEXISTENT",
            dec!(10),
            dec!(100.0),
            NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            dec!(0.0),
        );

        assert!(matches!(result, Err(SaleError::AssetNotFound(_))));
    }

    #[test]
    fn test_portfolio_sell_insufficient_quantity() {
        let mut portfolio = Portfolio::new();
        let mut engine = GermanTaxEngine::with_defaults();

        portfolio.add_lot(
            "TEST",
            TaxLot::new(
                AssetClass::Stock,
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                dec!(50),
                dec!(100.0),
                dec!(0.0),
            ),
        );

        let result = portfolio.sell(
            &mut engine,
            "TEST",
            dec!(100), // Trying to sell more than available
            dec!(150.0),
            NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            dec!(0.0),
        );

        assert!(matches!(
            result,
            Err(SaleError::InsufficientQuantity {
                requested: _,
                available: _
            })
        ));
    }

    #[test]
    fn test_portfolio_run_personal_income_year_end() {
        let mut portfolio = Portfolio::new();
        let mut engine = GermanTaxEngine::new(TaxConfig {
            tax_free_income_limit: dec!(0),
            personal_income_tax_rate: dec!(0.42),
            soli_surcharge: dec!(0.055),
            church_tax_rate: dec!(0),
            allowance_limit: dec!(0),
            ..Default::default()
        });

        portfolio.add_lot(
            "BTC",
            TaxLot::new(
                AssetClass::Crypto,
                NaiveDate::from_ymd_opt(2024, 6, 1).unwrap(),
                dec!(1),
                dec!(20000.0),
                dec!(0.0),
            ),
        );

        // Sell within one year so the gain is subject to personal income tax
        let sale_result = portfolio
            .sell(
                &mut engine,
                "BTC",
                dec!(1),
                dec!(25000.0),
                NaiveDate::from_ymd_opt(2024, 12, 1).unwrap(),
                dec!(0.0),
            )
            .expect("sale should succeed");

        // Year-end tax is deferred until personal income processing
        assert_eq!(sale_result.total_tax_due, dec!(0));
        assert_eq!(
            engine.buckets().personal_income_gains_year_end,
            dec!(5000),
            "Gain should accumulate for year-end processing"
        );

        let tax_due = portfolio.run_year_end_personal_income(&mut engine);

        // 5,000 gain * 42% = 2,100; soli (5.5%) adds 115.5; total ≈ 2,215.5
        let expected_tax = dec!(5000) * dec!(0.42) * (dec!(1) + dec!(0.055));
        assert!(
            (tax_due - expected_tax).abs() < dec!(0.01),
            "Expected {} tax, got {}",
            expected_tax,
            tax_due
        );
    }

    #[test]
    fn test_portfolio_run_vap_with_prices_mid_year_acquisition() {
        // Two ETF lots: one before year, one mid-year. Ensure mid-year lot uses acquisition price.
        let mut portfolio = Portfolio::new();
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(0.0255),
            allowance_limit: dec!(0),
            church_tax_rate: dec!(0),
            ..Default::default()
        });

        // Lot 1: held at year start
        portfolio.add_lot(
            "ETF",
            TaxLot::new(
                AssetClass::EtfEquity,
                NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                dec!(100),
                dec!(100.0),
                dec!(0.0),
            ),
        );

        // Lot 2: acquired mid-year at lower price (should use 80 as start price)
        portfolio.add_lot(
            "ETF",
            TaxLot::new(
                AssetClass::EtfEquity,
                NaiveDate::from_ymd_opt(2023, 6, 1).unwrap(),
                dec!(20),
                dec!(80.0),
                dec!(0.0),
            ),
        );

        let mut prices = std::collections::HashMap::new();
        prices.insert(
            "ETF".to_string(),
            YearPrices {
                start: dec!(100.0), // applies to lot 1
                end: dec!(110.0),
            },
        );

        let vap_tax = portfolio
            .run_year_end_vap_with_prices(&mut engine, 2023, &prices)
            .expect("prices provided");

        // 1. Calculate Basisertrag (Base Yield): V = Start Value * 2.55% * 0.7
        //    * Lot 1 (Full Year): 100u * 100.0 * 2.55% * 0.7 = 178.50
        //    * Lot 2 (7/12 Pro-Rata, using 80.0 cost as start): 20u * 80.0 * 2.55% * 0.7 * (7/12) ≈ 16.66
        // 2. Cap VAP at Actual Appreciation: (End Price 110.0 - Start Price) * Units
        //    * Lot 1 Appreciation: (110.0 - 100.0) * 100 = 1,000.0 (Cap is 178.50)
        //    * Lot 2 Appreciation: (110.0 - 80.0) * 20 = 600.0 (Cap is 16.66)
        // 3. Apply Partial Exemption (30% TFS):
        //    * Total VAP Pre-Tax: 178.50 + 16.66 = 195.16
        //    * Taxable VAP: 195.16 * 70% ≈ 136.61
        // 4. Calculate Final Tax (at 26.375% Effective Rate):
        //    * VAP Tax Due: 136.61 * 26.375% ≈ 36.03
        assert!(
            (vap_tax - dec!(36.0)).abs() < dec!(0.5),
            "VAP tax should account for mid-year acquisition price, got {}",
            vap_tax
        );

        // VAP bases should be > 0 on both lots
        let lots = portfolio.get_lots("ETF").unwrap();
        assert!(lots[0].accumulated_vap_base > dec!(0));
        assert!(lots[1].accumulated_vap_base > dec!(0));
    }

    #[test]
    fn test_portfolio_end_to_end_readme_example() {
        // Mirrors the README and src/bin/main.rs example to guard against regressions.
        let mut portfolio = Portfolio::new();
        let mut engine = GermanTaxEngine::new(TaxConfig {
            basiszins: dec!(0.0255),        // Basiszins of 2.55%
            allowance_limit: dec!(1_000.0), // Sparerpauschbetrag of 1_000 EUR
            church_tax_rate: dec!(0.0),     // No church tax
            ..Default::default()
        });

        // Initial state
        assert_eq!(engine.buckets.general_loss_pot, dec!(0.0));

        // Jan 1, 2023: Buy 100 ETF shares @ 50 € + 10 € fees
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

        // Jun 1, 2023: Buy 50 more shares @ 60 € + 5 € fees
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

        // Year-end 2023: Personal income tax calculation (should be zero)
        let personal_income_tax = portfolio.run_year_end_personal_income(&mut engine);
        assert_eq!(personal_income_tax.round_dp(2), dec!(0.0));

        // Reset the year -> allowance and private disposal gains reset
        engine.reset_year();

        // Start of year 2024: Vorabpauschale (VAP) calculation for the year 2023
        let prices_2023 = std::collections::HashMap::from([(
            "ETF".to_string(),
            YearPrices {
                start: dec!(50.0), // Value per share on Jan 1, 2023
                end: dec!(70.0),   // Value per share on Dec 31, 2023
            },
        )]);

        let vap_tax = portfolio
            .run_year_end_vap_with_prices(&mut engine, 2023, &prices_2023)
            .unwrap();

        assert_eq!(vap_tax.round_dp(2), dec!(0.0));
        assert_eq!(engine.buckets.allowance_used.round_dp(2), dec!(84.34));

        // Apr 1, 2024: Sell 60 shares at a loss @ 40 € + 2 € fees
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

        assert_eq!(engine.buckets.general_loss_pot.round_dp(2), dec!(463.08));
        assert_eq!(loss_result.total_capital_gain.round_dp(2), dec!(-608.00));

        // Nov 1, 2024: Sell the whole portfolio (remaining 90 shares) at 80 € + 15 € fees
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

        assert_eq!(result.total_capital_gain.round_dp(2), dec!(2_176));
        assert_eq!(result.total_taxable_gain.round_dp(2), dec!(97.60)); // ≈ 97.59 €
        assert_eq!(result.total_tax_due.round_dp(2), dec!(25.74)); // ≈ 25.79 €
        assert_eq!(engine.buckets.allowance_used.round_dp(2), dec!(1_000.0)); // Allowance was used up
        assert_eq!(engine.buckets.general_loss_pot.round_dp(2), dec!(0.0)); // Loss pot was used up
    }
}
