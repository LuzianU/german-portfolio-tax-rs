# German Investment Tax Guide

A comprehensive guide to understanding how investment income is taxed in Germany. This document explains the key concepts, calculations, and rules that apply to stocks, ETFs, cryptocurrencies, and other investment assets.

> **Disclaimer**: This guide is for educational purposes only and does not constitute tax advice. German tax law is complex and subject to change. Always consult a qualified Steuerberater (tax advisor) for your specific situation.

---

## Table of Contents

1. [Introduction: Two Tax Regimes](#1-introduction-two-tax-regimes)
2. [Abgeltungsteuer (Flat-Rate Withholding Tax)](#2-abgeltungsteuer-flat-rate-withholding-tax)
3. [Sparerpauschbetrag (Saver's Allowance)](#3-sparerpauschbetrag-savers-allowance)
4. [Teilfreistellung (Partial Tax Exemption for Funds)](#4-teilfreistellung-partial-tax-exemption-for-funds)
5. [Vorabpauschale (Annual Prepayment Tax on Funds)](#5-vorabpauschale-annual-prepayment-tax-on-funds)
6. [Verlusttöpfe (Loss Buckets)](#6-verlusttöpfe-loss-buckets)
7. [Private Veräußerungsgeschäfte (§ 23 EStG)](#7-private-veräußerungsgeschäfte--23-estg)
8. [Cost Basis and Fees](#8-cost-basis-and-fees)
9. [Asset Class Summary](#9-asset-class-summary)
10. [Practical Year-End Checklist](#10-practical-year-end-checklist)
11. [Important Caveats](#11-important-caveats)

---

## 1. Introduction: Two Tax Regimes

Germany has two distinct tax regimes for investment income, and understanding which one applies to your assets is fundamental:

### Einkünfte aus Kapitalvermögen (§ 20 EStG)
Capital income from:
- **Stocks** (Aktien)
- **ETFs and mutual funds** (Investmentfonds)
- **Bonds** (Anleihen)
- **Dividends** (Dividenden)
- **Interest** (Zinsen)

These are taxed under the **Abgeltungsteuer** system at a flat rate.

### Private Veräußerungsgeschäfte (§ 23 EStG)
Private disposal transactions from:
- **Cryptocurrencies** (Kryptowährungen)
- **Physical gold** and gold ETCs with delivery rights (Auslieferungsanspruch)
- **Other "private assets"** not classified as capital assets

These are taxed at your **personal income tax rate** (Einkommensteuersatz), but benefit from a 1-year holding period for tax-free treatment.

---

## 2. Abgeltungsteuer (Flat-Rate Withholding Tax)

The Abgeltungsteuer is Germany's flat-rate tax on capital income, introduced in 2009 to simplify taxation of investment returns.

### Components

| Component | Rate | Description |
|-----------|------|-------------|
| **Kapitalertragsteuer** | 25.00% | Base capital gains tax |
| **Solidaritätszuschlag** | 5.50% | Solidarity surcharge (on the tax, not the gain) |
| **Kirchensteuer** | 8% or 9% | Church tax (optional, on the tax) |

### Calculating the Effective Tax Rate

The total tax is not simply additive because:
1. Solidaritätszuschlag is calculated on the Kapitalertragsteuer
2. Kirchensteuer is deductible, which reduces the effective Kapitalertragsteuer

**Without Kirchensteuer:**
```
Effective rate = 25% × (1 + 5.5%) = 26.375%
```

**With Kirchensteuer (9%):**
The church tax is deductible from the tax base, creating a circular calculation. The formula is:

```
Effective KESt = 25% ÷ (1 + 25% × 9%) = 24.4499%
Total rate = 24.4499% × (1 + 5.5% + 9%) = 27.9951%
```

**With Kirchensteuer (8% - Bayern/Baden-Württemberg):**
```
Effective KESt = 25% ÷ (1 + 25% × 8%) = 24.5098%
Total rate = 24.5098% × (1 + 5.5% + 8%) = 27.8186%
```

### Example: Tax on a Stock Sale

You bought 100 shares of a company at 50 EUR each and sold them at 75 EUR each.

```
Purchase cost:     100 × 50 EUR = 5,000 EUR
Sale proceeds:     100 × 75 EUR = 7,500 EUR
Capital gain:      7,500 - 5,000 = 2,500 EUR

Tax (no church tax):
  Kapitalertragsteuer: 2,500 × 25% = 625.00 EUR
  Solidaritätszuschlag: 625 × 5.5% = 34.38 EUR
  Total tax: 659.38 EUR (26.375%)

Tax (with 9% Kirchensteuer):
  Total tax: 2,500 × 27.9951% = 699.88 EUR
```

---

## 3. Sparerpauschbetrag (Saver's Allowance)

The Sparerpauschbetrag is an annual tax-free allowance for capital income.

### Current Limits (since 2023)

| Filing Status | Allowance |
|---------------|-----------|
| Single (Einzelveranlagung) | 1,000 EUR |
| Married filing jointly (Zusammenveranlagung) | 2,000 EUR |

### Key Characteristics

- **Applied first**: The allowance is deducted before calculating tax
- **Annual reset**: Unused allowance does NOT carry over to the next year
- **Use it or lose it**: Any unused portion expires on December 31
- **Freistellungsauftrag**: You can distribute your allowance across multiple banks

### Example: Using the Sparerpauschbetrag

Anna is single and makes the following sales in 2024:

| Date | Asset | Gain/Loss |
|------|-------|-----------|
| March | ETF A | +400 EUR |
| June | Stock B | +800 EUR |
| October | Stock C | -200 EUR |

```
Step 1: Net capital gains = 400 + 800 - 200 = 1,000 EUR
Step 2: Apply Sparerpauschbetrag = 1,000 - 1,000 = 0 EUR taxable
Step 3: Tax due = 0 EUR
```

Now suppose Anna had one more sale:

| Date | Asset | Gain/Loss |
|------|-------|-----------|
| November | ETF D | +500 EUR |

```
Step 1: Net capital gains = 1,000 + 500 = 1,500 EUR
Step 2: Apply Sparerpauschbetrag = 1,500 - 1,000 = 500 EUR taxable
Step 3: Tax due = 500 × 26.375% = 131.88 EUR
```

---

## 4. Teilfreistellung (Partial Tax Exemption for Funds)

The Teilfreistellung is a partial exemption that reduces the taxable portion of gains (and losses!) from investment funds. It was introduced with the Investmentsteuerreformgesetz 2018 to compensate investors for taxes already paid at the fund level.

### Exemption Rates by Fund Type

| Fund Type | Equity Quota | Teilfreistellung |
|-----------|--------------|------------------|
| **Aktienfonds** (Equity fund) | > 51% | 30% |
| **Mischfonds** (Mixed fund) | 25% - 51% | 15% |
| **Immobilienfonds** (Real estate fund, domestic) | — | 60% |
| **Immobilienfonds** (Real estate fund, foreign) | — | 80% |
| **Other funds** (Rentenfonds, etc.) | < 25% | 0% |

### How It Works

The Teilfreistellung reduces both:
- **Gains** (you pay less tax on profits)
- **Losses** (you can offset less against other gains)

This symmetry is important for tax planning.

### Example: Selling an Equity ETF

You sell an MSCI World ETF (Aktienfonds with >51% equity) with a 10,000 EUR gain.

```
Gross gain:                    10,000 EUR
Teilfreistellung (30%):        -3,000 EUR
Taxable gain:                   7,000 EUR

Assuming no Sparerpauschbetrag remaining:
Tax (26.375%):                  1,846.25 EUR

Effective tax rate on gross gain: 18.46%
```

### Example: Teilfreistellung on Losses

You sell the same ETF type but with a 5,000 EUR loss.

```
Gross loss:                     5,000 EUR
Teilfreistellung (30%):        -1,500 EUR
Loss added to Verlusttopf:      3,500 EUR
```

You can only use 3,500 EUR (not 5,000 EUR) to offset future gains.

---

## 5. Vorabpauschale (Annual Prepayment Tax on Funds)

The Vorabpauschale is an annual prepayment tax on investment funds, designed to ensure that accumulating funds (thesaurierende Fonds) don't defer taxation indefinitely.

### What Triggers It

- You hold an investment fund (ETF, mutual fund) on January 1st
- The fund's value increased during the previous year
- The Basiszins (base interest rate) is positive

### The Calculation

```
Basisertrag = Fund value at year start × Basiszins × 0.7
```

The **Basiszins** is published annually by the Deutsche Bundesbank based on long-term government bond yields.

| Year | Basiszins |
|------|-----------|
| 2024 | 2.29% |
| 2023 | 2.55% |
| 2022 | -0.05% (no VAP) |
| 2021 | -0.45% (no VAP) |

### Caps and Limits

The Vorabpauschale is capped at the **actual price appreciation**:

```
Vorabpauschale = min(Basisertrag, Wertsteigerung)
```

If the fund's price fell during the year, **no Vorabpauschale is due**.

### Pro-Rata for Mid-Year Purchases

If you bought the fund during the year, the Vorabpauschale is calculated pro-rata:

```
Months held = 13 - purchase month
Pro-rata Basisertrag = Full Basisertrag × (Months held / 12)
```

### Avoiding Double Taxation

The accumulated Vorabpauschale is tracked and **deducted from your gain when you sell**. This prevents you from being taxed twice on the same appreciation. When you sell at a loss, the Vorabpauschale is combined with the loss and added to the loss pot.

### Example: Full Vorabpauschale Calculation

You hold 500 units of an equity ETF worth 100 EUR each on January 1, 2024.

```
Fund value at year start:     500 × 100 EUR = 50,000 EUR
Basiszins 2024:               2.29%
Basisertrag:                  50,000 × 2.29% × 0.7 = 801.50 EUR

Fund value at year end:       500 × 108 EUR = 54,000 EUR
Actual appreciation:          54,000 - 50,000 = 4,000 EUR

Vorabpauschale (capped):      min(801.50, 4,000) = 801.50 EUR

After Teilfreistellung (30%): 801.50 × 70% = 561.05 EUR
After Sparerpauschbetrag:     561.05 - 1,000 = 0 EUR (if unused)

Tax due: 0 EUR (covered by allowance)
```

If no allowance was available:
```
Tax due: 561.05 × 26.375% = 147.98 EUR
```

### Example: Vorabpauschale Deduction on Sale

Continuing from above, you sell the ETF two years later at 120 EUR per unit.

```
Sale proceeds:                500 × 120 EUR = 60,000 EUR
Purchase cost:                500 × 100 EUR = 50,000 EUR
Gross capital gain:           60,000 - 50,000 = 10,000 EUR

Accumulated Vorabpauschale:   801.50 EUR (from year 1) + 850 EUR (year 2)
                              = 1,651.50 EUR

Adjusted gain:                10,000 - 1,651.50 = 8,348.50 EUR
After Teilfreistellung (30%): 8,348.50 × 70% = 5,843.95 EUR

Tax due: 5,843.95 × 26.375% = 1,541.34 EUR
```

---

## 6. Verlusttöpfe (Loss Buckets)

Germany maintains separate "loss buckets" (Verlusttöpfe) to track capital losses. These losses can offset future gains, but with important restrictions.

### The Three Loss Buckets

| Bucket | German Name | What Goes In | What It Can Offset |
|--------|-------------|--------------|-------------------|
| **Stock losses** | Aktienverlusttopf | Losses from selling stocks | **Only stock gains** |
| **General losses** | Allgemeiner Verlusttopf | Losses from ETFs, bonds, etc. | **Any capital gains** (including stocks) |
| **Private disposal losses** | Verlusttopf § 23 EStG | Losses from crypto, gold (held < 1 year) | **Only § 23 gains** |

### The Critical Asymmetry: Aktienverlusttopf

This is one of the most misunderstood aspects of German tax law:

> **Stock losses can ONLY offset stock gains.**  
> **But ETF/general losses CAN offset stock gains.**

This creates what's known as the **"Aktienverlust-Falle"** (stock loss trap).

### Example: The Aktienverlust-Falle

Thomas has the following transactions:

| Transaction | Amount |
|-------------|--------|
| Loss on Stock A | -3,000 EUR |
| Gain on ETF B | +5,000 EUR |

```
Stock loss goes to:           Aktienverlusttopf = 3,000 EUR
ETF gain (after 30% TFS):     5,000 × 70% = 3,500 EUR taxable

Can he offset? NO!
The stock loss cannot be used against ETF gains.

Tax due: 3,500 × 26.375% = 923.13 EUR
Remaining in Aktienverlusttopf: 3,000 EUR (carried forward)
```

### Example: The Reverse Works

Now consider Maria:

| Transaction | Amount |
|-------------|--------|
| Loss on ETF A | -3,000 EUR (→ 2,100 EUR after TFS) |
| Gain on Stock B | +5,000 EUR |

```
ETF loss goes to:             Allgemeiner Verlusttopf = 2,100 EUR
Stock gain:                   5,000 EUR taxable

Can she offset? YES!
General losses CAN offset stock gains.

Taxable gain: 5,000 - 2,100 = 2,900 EUR
Tax due: 2,900 × 26.375% = 764.88 EUR
```

### Verlustvortrag (Loss Carryforward)

- Losses carry forward **indefinitely** until used
- There is **no time limit** for using accumulated losses
- Losses are applied **before** the Sparerpauschbetrag
- Loss buckets persist across tax years (they don't reset on January 1)

### Order of Application

When you have a gain, the system applies offsets in this order:

1. **Specific loss bucket** (Aktienverlusttopf for stocks)
2. **General loss bucket** (for all capital gains)
3. **Sparerpauschbetrag** (annual allowance)
4. **Tax calculation** on remaining amount

---

## 7. Private Veräußerungsgeschäfte (§ 23 EStG)

Certain assets are not considered "capital assets" under German law and are instead taxed as private disposal transactions under § 23 EStG.

### What Qualifies

- **Cryptocurrencies** (Bitcoin, Ethereum, etc.)
- **Gold ETCs with Auslieferungsanspruch** (physical delivery right, e.g., Xetra-Gold, EUWAX Gold II)
- **Physical precious metals**
- **Art, collectibles** (if sold within 1 year)

### Key Differences from Abgeltungsteuer

| Aspect | Abgeltungsteuer (§ 20) | Private Veräußerung (§ 23) |
|--------|------------------------|----------------------------|
| Tax rate | Flat 25% + Soli + KiSt | Personal income tax rate + Soli* + KiSt |
| Holding period benefit | None | Tax-free after 1 year |
| Tax-free limit | Sparerpauschbetrag (1,000 EUR) | Freigrenze (1,000 EUR) |
| Loss offset | Against capital gains | Only against § 23 gains |

*Soli only applies if your total Einkommensteuer exceeds the Soli-Freigrenze (see below).

### The Spekulationsfrist (1-Year Holding Period)

If you hold a § 23 asset for **more than one year** (366+ days), any gain is **completely tax-free**.

```
Purchase date: January 15, 2023
Tax-free sale: January 16, 2024 or later
```

### Freigrenze vs. Freibetrag

The 1,000 EUR limit for § 23 gains is a **Freigrenze** (exemption threshold), NOT a Freibetrag (allowance):

| Type | How It Works |
|------|--------------|
| **Freibetrag** (allowance) | First X EUR is tax-free, rest is taxed |
| **Freigrenze** (threshold) | Below X EUR = no tax; Above X EUR = **entire amount** taxed |

### Example: Freigrenze in Action

**Scenario A**: Crypto gains of 999 EUR
```
Below Freigrenze: Tax = 0 EUR
```

**Scenario B**: Crypto gains of 1,001 EUR (high earner above Soli-Freigrenze)
```
Above Freigrenze: ENTIRE 1,001 EUR is taxable
Tax (at 42% marginal rate + 5.5% Soli): 1,001 × 44.31% = 443.55 EUR
```

**Scenario C**: Crypto gains of 1,001 EUR (modest earner below Soli-Freigrenze)
```
Above Freigrenze: ENTIRE 1,001 EUR is taxable
Tax (at 30% marginal rate, no Soli): 1,001 × 30% = 300.30 EUR
```

This cliff effect means you should carefully manage your § 23 gains to stay below 1,000 EUR if close to the threshold.

### Solidaritätszuschlag Freigrenze for § 23 Income

Unlike the Abgeltungsteuer (where Soli is always applied), the Solidaritätszuschlag on personal income tax has its own exemption threshold. Since 2021, Soli is only levied if your **total Einkommensteuer** exceeds:

| Filing Status | Soli-Freigrenze (2024/2025) |
|---------------|---------------------------|
| Single (Einzelveranlagung) | 18,130 EUR |
| Married (Zusammenveranlagung) | 36,260 EUR |

This threshold applies to your **total income tax liability**, not just the tax on § 23 gains.

**What this means in practice:**
- If your total Einkommensteuer is below 18,130 EUR → **No Soli** on any income, including crypto
- This corresponds roughly to a taxable income of ~66,000 EUR for singles
- Most average earners with modest crypto gains will not pay Soli

### The Milderungszone (Mitigation Zone)

When your income tax is just above the Freigrenze, Soli doesn't jump immediately to 5.5%. Instead, there's a gradual phase-in called the Milderungszone:

```
Soli = min(5.5% × total tax, 11.9% × (total tax - Freigrenze))
```

This prevents a cliff effect when crossing the Soli threshold.

### Example: Soli Freigrenze Impact

**Person A**: Student with 8,000 EUR taxable income + 5,000 EUR crypto gain
```
Regular income tax: ~0 EUR (below Grundfreibetrag)
Tax on crypto: 5,000 × 14% = 700 EUR (lowest bracket)
Total Einkommensteuer: 700 EUR

Below Soli-Freigrenze (18,130 EUR): No Soli!
Total tax: 700 EUR
```

**Person B**: High earner with 80,000 EUR taxable income + 5,000 EUR crypto gain
```
Total Einkommensteuer: ~25,000 EUR (well above Freigrenze)
Soli applies: 25,000 × 5.5% = 1,375 EUR

The crypto portion's share of Soli: proportionally included
```

### Example: Crypto Taxation

Lisa bought 1 Bitcoin at 20,000 EUR and sold it at 35,000 EUR.

**If sold after 11 months (within Spekulationsfrist):**
```
Gain: 35,000 - 20,000 = 15,000 EUR
Above Freigrenze: Fully taxable

Assuming 42% tax bracket and total Einkommensteuer above Soli-Freigrenze:
  Einkommensteuer: 15,000 × 42% = 6,300 EUR
  Solidaritätszuschlag: 6,300 × 5.5% = 346.50 EUR
  Total tax: 6,646.50 EUR

If Lisa's total Einkommensteuer were below 18,130 EUR:
  Total tax: 6,300 EUR (no Soli)
```

**If sold after 13 months (beyond Spekulationsfrist):**
```
Gain: 35,000 - 20,000 = 15,000 EUR
Tax: 0 EUR (completely tax-free!)
```

### Gold ETCs: The Auslieferungsanspruch Rule

Not all gold ETCs qualify for § 23 treatment. Only those with a contractual right to physical delivery (Auslieferungsanspruch) are treated as "physical gold":

| Product | Auslieferungsanspruch | Tax Treatment |
|---------|----------------------|---------------|
| Xetra-Gold | Yes | § 23 EStG (tax-free after 1 year) |
| EUWAX Gold II | Yes | § 23 EStG (tax-free after 1 year) |
| Most other gold ETCs | No | Abgeltungsteuer (no holding period benefit) |

---

## 8. Cost Basis and Fees

Proper calculation of your cost basis (Anschaffungskosten) is essential for accurate tax reporting.

### What's Included in Cost Basis

Your Anschaffungskosten include:
- Purchase price of the asset
- **Anschaffungsnebenkosten** (incidental acquisition costs):
  - Broker commissions
  - Exchange fees
  - Bank charges
  - Stamp duties (if applicable)

### What Reduces Your Gain

Your Veräußerungskosten (sale costs) are deducted from proceeds:
- Broker commissions on sale
- Exchange fees
- Any other direct sale costs

### Example: Impact of Fees

You buy and sell a stock position:

```
Purchase:
  100 shares × 50 EUR = 5,000 EUR
  Broker fee: 10 EUR
  Total Anschaffungskosten: 5,010 EUR

Sale:
  100 shares × 70 EUR = 7,000 EUR
  Broker fee: 10 EUR
  Net proceeds: 6,990 EUR

Capital gain: 6,990 - 5,010 = 1,980 EUR
```

Without accounting for fees, the gain would appear to be 2,000 EUR. The 20 EUR in fees saved you 5.28 EUR in tax (at 26.375%).

### FIFO Principle (First In, First Out)

When you sell only part of a position, German tax law requires using the **FIFO method**:

> The shares you bought first are considered sold first.

### Example: Partial Sale with FIFO

You made three purchases of the same ETF:

| Date | Shares | Price | Total |
|------|--------|-------|-------|
| Jan 2022 | 50 | 80 EUR | 4,000 EUR |
| Jun 2022 | 30 | 90 EUR | 2,700 EUR |
| Jan 2023 | 20 | 100 EUR | 2,000 EUR |

In December 2023, you sell 60 shares at 120 EUR each.

```
Under FIFO, you're selling:
  - All 50 shares from Jan 2022 (cost: 4,000 EUR)
  - 10 shares from Jun 2022 (cost: 10 × 90 = 900 EUR)

Sale proceeds: 60 × 120 EUR = 7,200 EUR
Cost basis: 4,000 + 900 = 4,900 EUR
Capital gain: 7,200 - 4,900 = 2,300 EUR
```

Your remaining position:
- 20 shares from Jun 2022 at 90 EUR
- 20 shares from Jan 2023 at 100 EUR

---

## 9. Asset Class Summary

Quick reference for how different asset classes are taxed:

| Asset Class | Tax Regime | Teilfreistellung | Holding Period Benefit | Loss Bucket |
|-------------|------------|------------------|----------------------|-------------|
| **Individual stocks** | Abgeltungsteuer | 0% | None | Aktienverlusttopf |
| **Equity ETFs** (>51% stocks) | Abgeltungsteuer | 30% | None | Allgemeiner Verlusttopf |
| **Mixed ETFs** (25-51% stocks) | Abgeltungsteuer | 15% | None | Allgemeiner Verlusttopf |
| **Bond ETFs** (<25% stocks) | Abgeltungsteuer | 0% | None | Allgemeiner Verlusttopf |
| **Real estate funds** (domestic) | Abgeltungsteuer | 60% | None | Allgemeiner Verlusttopf |
| **Real estate funds** (foreign) | Abgeltungsteuer | 80% | None | Allgemeiner Verlusttopf |
| **Bonds** (direct) | Abgeltungsteuer | 0% | None | Allgemeiner Verlusttopf |
| **Dividends** | Abgeltungsteuer | 0%* | None | N/A (income) |
| **Cryptocurrency** | § 23 EStG | 0% | Tax-free after 1 year | § 23 Verlusttopf |
| **Gold ETC** (with Auslieferung) | § 23 EStG | 0% | Tax-free after 1 year | § 23 Verlusttopf |
| **Gold ETC** (without Auslieferung) | Abgeltungsteuer | 0% | None | Allgemeiner Verlusttopf |

*Dividends from equity funds receive the fund's Teilfreistellung rate.

---

## 10. Practical Year-End Checklist

### Before December 31

**1. Check Your Sparerpauschbetrag Usage**
```
Have you used your full 1,000 EUR (or 2,000 EUR)?
If not, consider realizing gains to use the tax-free allowance.
```

**2. Tax-Loss Harvesting (Verlusttopf aufbauen)**
```
Do you have positions with unrealized losses?
Selling them creates losses that carry forward indefinitely.
You can immediately repurchase (no wash sale rule in Germany).
```

**3. Check Your Loss Buckets**
```
Do you have losses in your Aktienverlusttopf?
If so, prioritize realizing stock GAINS to use them.
Remember: Stock losses can only offset stock gains!
```

**4. Vorabpauschale Liquidity**
```
The Vorabpauschale tax is due in January.
Ensure you have cash available (your broker may debit your account).
The amount depends on your ETF holdings and the Basiszins.
```

**5. § 23 Gains Management**
```
Are your crypto/gold gains close to the 1,000 EUR Freigrenze?
Stay below to avoid the cliff effect, or defer sales to next year.
```

### Holding Period Planning

**For Crypto and Gold ETCs:**
```
Check acquisition dates of positions you plan to sell.
Waiting a few extra days/weeks to cross the 1-year mark
can save you your entire tax liability.
```

---

## 11. Important Caveats

### This Is Not Tax Advice

German tax law is complex and subject to interpretation. Court rulings, legislative changes, and individual circumstances can significantly affect your tax situation. Always consult a qualified Steuerberater.

### Günstigerprüfung (More Favorable Assessment)

If your personal income tax rate is below 25%, you can apply for Günstigerprüfung in your tax return. This allows your capital gains to be taxed at your lower personal rate instead of the flat 25%.

This is relevant for:
- Students with little income
- Retirees with low pensions
- Anyone with taxable income in the lowest brackets

### Solidaritätszuschlag Exemption

Since 2021, most Germans no longer pay the Solidaritätszuschlag. It only applies if your total Einkommensteuer exceeds 18,130 EUR (single) or 36,260 EUR (married). This is particularly relevant for § 23 EStG income (crypto, gold), where Soli is not automatically withheld and depends on your overall tax situation.

### Automatic Withholding vs. Tax Return

German brokers automatically withhold Kapitalertragsteuer on your gains. However, you may want to file a tax return (Anlage KAP) if:

- You have losses at one broker and gains at another
- You didn't provide a Freistellungsauftrag
- You want to apply for Günstigerprüfung
- You have foreign brokerage accounts (they don't withhold German tax)
- You have § 23 gains (crypto, gold) that aren't automatically reported

### Foreign Brokers

If you use a foreign broker (e.g., Interactive Brokers, Degiro), they typically don't withhold German tax. You must:

1. Report all gains in your annual tax return
2. Calculate Vorabpauschale yourself
3. Track your own loss buckets
4. Pay estimated taxes or expect a bill

### Quellensteuer (Foreign Withholding Tax)

Dividends from foreign stocks often have withholding tax deducted at source. Germany has tax treaties with most countries allowing you to credit this against your German tax liability (Anrechnung), typically up to 15%.

### Annual Changes

The Basiszins for Vorabpauschale changes annually. Tax-free limits and rates can also change with new legislation. Stay informed about:

- Bundesbank Basiszins announcements (usually in January)
- Changes to Sparerpauschbetrag limits
- New rules for specific asset classes

---

## Summary

German investment taxation follows clear rules, but with important nuances:

1. **Most investments** are taxed at a flat ~26.4% (Abgeltungsteuer)
2. **Investment funds** get Teilfreistellung to reduce effective tax rates
3. **ETF holders** pay annual Vorabpauschale (credited against sale)
4. **Stock losses** are trapped and can only offset stock gains
5. **Crypto and gold** can be tax-free if held over 1 year
6. **Use your Sparerpauschbetrag** every year or lose it
7. **Track everything** - especially if using foreign brokers

Understanding these rules helps you make informed investment decisions and potentially save significant amounts in taxes through proper planning.

---

*Last updated: December 2025*
