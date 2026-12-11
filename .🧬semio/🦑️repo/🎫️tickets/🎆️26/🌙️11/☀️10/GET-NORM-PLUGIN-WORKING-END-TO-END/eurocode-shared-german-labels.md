# Eurocode Shared German Labels

The signed Eurocode replay reported only `Wind` on EN 1991 and `Sand` on EN 1997 as untranslated. Both are correct German words in the shown domain: the EN 1991 handcrafted wind mode declares `"Wind", "Wind"`, and the EN 1997 soil profile declares `SoilType::Sand => ("Sand", "Sand")`. The route fixture now admits each exact word only for its owning route; no global exemption was added.

The static browser-route contract, schema, synthetic verdicts and independent Python oracle passed: 5 tests, 75 assertions. The 16 browser tests were skipped because no origin was supplied; the signed route replay must still be rerun to validate the revised verdict against the actual browser evidence.
