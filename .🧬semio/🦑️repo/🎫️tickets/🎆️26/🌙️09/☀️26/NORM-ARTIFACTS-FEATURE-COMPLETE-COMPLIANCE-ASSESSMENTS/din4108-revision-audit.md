# DIN 4108 revision evidence audit

The live DIN 4108 `🧭️spec-trace/🔣️.json` and `🦀️.rs` identify D-05, D-10 and D-14 as not modelled. This audit inspected the family tree for the corrected D-14 figure numbers. No production changes were made.

## D-14: Supplement 2 corrigendum

[DIN Media, DIN 4108 Beiblatt 2 Berichtigung 1:2025-02](https://www.dinmedia.de/de/technische-regel/din-4108-beiblatt-2-berichtigung-1/381836517) publishes the corrections explicitly. These are comparison values for the specifically selected detail and modelling approach, conditional on its applicable geometry and boundary conditions, not universal limits on arbitrary junctions. The current family does not contain figure identifiers 222, 223, 375, 376, 386 or 388.

| Clause and figure | Corrected reference Ψ in W/(m·K) | Boundary fixtures for matching detail and method |
|---|---|---|
| 7.13.3, figure 222, Ersatzmodell | ≤ 0.08 | 0.08 passes; 0.081 fails |
| 7.13.3, figure 223, Ersatzmodell | ≤ 0.01 | 0.01 passes; 0.011 fails |
| 7.26, figure 386, Ersatzmodell | ≤ 0.20 | 0.20 passes; 0.201 fails |
| 7.26, figure 386, detailed model | ≤ −0.10 | −0.10 passes; −0.099 fails |
| 7.26, figure 388, Ersatzmodell | ≤ 0.22 | 0.22 passes; 0.221 fails |
| 7.26, figure 388, detailed model | ≤ −0.10 | −0.10 passes; −0.099 fails |

DIN also reports in 7.23.3 figures 375 and 376 that ≥300 is corrected to ≤300. The public summary does not identify the measured dimension, units or detail conditions; do not model that comparison without consulting the complete corrected figure. Table 33 row 147 limits the Tiefgarage selection to material 4; tables 35 row 155 and 36 row 159 remove the need for both interior wall flank insulations for pictorial equivalence, while retaining the interior wall minimum thermal protection. These require explicit detail and material inputs.

## D-05: DIN 4108-2:2026-05

[DIN Media exact-edition notice](https://www.dinmedia.de/de/norm/din-4108-2/401017482) states section 5 thermal-resistance requirements apply to rooms with setpoint ≥12 °C including indirectly heated connected rooms; section 6 thermal-bridge requirements apply at ≥19 °C including indirectly heated rooms; section 8 summer protection applies to Aufenthaltsräume. Boundary applicability fixtures should distinguish 11.99/12 °C and 18.99/19 °C, with indirect-heating cases. DIN identifies revised table 3, an alternative minimum surface-temperature proof, modified transparent and roller-shutter requirements and new shading factors, but its public notice does not provide the numerical rows or detailed conditions. Obtain the actual 2026 text before assigning those values or treating the old calculation as the new edition.

## D-10: DIN/TS 4108-8:2022-09

[DIN Media](https://www.dinmedia.de/de/vornorm/din-ts-4108-8/334887079) identifies new informative annexes D–H for moisture-protection ventilation, graphical examples, calculation under DIN 1946-6 and DIN 18017-3, open-window airflow, and room-specific moisture loads. Exact-edition [secondary expert evidence](https://isv-baumann.de/schimmelcheck.html) describes 4.2.1 as a possible mould-growth indication when surface RH exceeds 80% for at least 12 hours on each of five consecutive days. This is a risk indication rather than a deterministic prediction or universal pass/fail criterion. An hourly input fixture with five consecutive days each having 12 values at 81% meets the stated exposure pattern; replacing one day with 11 such hours does not. Confirm exact wording, measurement and aggregation assumptions in the full technical specification before implementing. Its public preview does not expose the provision itself, so the secondary source alone is insufficient to certify full normative compliance.
