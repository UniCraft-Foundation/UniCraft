# UniCraft Foundation Analytics Dashboard Manual

## Overview

The Foundation Analytics Dashboard (`website/admin/dashboard.html`) provides global visibility into UniCraft ecosystem usage, geographic distribution, language prioritization, and module performance.

## Key Indicators & Formulae

1. **Localization Priority Score Formula**:
   $$\text{Score} = (\text{Active Devices} \times 3.0) + (\text{Country Spread} \times 5.0) + \text{Demand Weight}$$
   - Recommends translation priority (High, Medium, Normal) for unsupported locales.
2. **Crash-Free Rate**:
   $$\text{Rate} = \frac{\text{Successful / Completed Sessions}}{\text{Total Sessions}} \times 100\%$$
3. **Geographic World Map**:
   - Interactive canvas displaying active devices per ISO country code (e.g. Tunisia `TN`, France `FR`, Germany `DE`, US `US`, Japan `JP`).

## CSV Data Export

Administrators can click **Export Aggregated CSV** to download anonymized country statistics for offline reporting.
