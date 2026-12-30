# Results units coverage

Scenario 98b exercises SI/IP volume editing, a no-drift commit, converted annual summary and CSV, and German naming. The conversion table and report measurement implementation have existing language-neutral fixtures and Rust tests. The independent Python exact-rational oracle ran successfully through repo tools exec --light python: it checked the 35 Rust table rows, 245 conversions, 11 displayed and 20 typed cases, plus report fixtures for 10 figures, 6 labels and 5 quoted thresholds. Its maximum f64 round-trip discrepancy was 1.55e-15.

The oracle checks the table and fixture generation, not execution of the Rust tests, report rendering, CSV export, or the end-to-end browser scenario. Source inspection did not establish a specific additional defect in the 98b flow; no units implementation was changed.
