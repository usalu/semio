# Norm replica regression recovery inventory

The 02:48 stock trace failure happened while replicated source was changing. Re-read all target files immediately before any repair, compare the exact live preimage with the retained version, and preserve intervening peer changes.

- EN1998 catalogue: current SHA-256 `7ffb0bfeb667fa0aea9698a5dd516afd5dad590e12a7d02ce5eaeb0d2249a7bf`; retained `.cache/f/lost/1797006307774-000002-g1-m05/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/📇️catalogue/🦀️.rs`, SHA `1870d47b4f7fe6a31a2313d794a9d38f55b7bd5d23e80b16bf4954351a9cf033`.
- EN1998 inputs: current SHA `692057b0290d95ba6a77c5f19d5328fbe34a5dd80dc0dbd324977b9b85bd4f8e`; retained `.cache/f/lost/1797006307774-000003-g1-m05/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/📇️catalogue/📚️inputs/🦀️.rs`, SHA `6fa685aacbd8ba81ed042abff0dac4fe4b62a0f23d157dd13e66f99c3c0403d0`. Both current hashes equal previously recorded losing preimages; the prior recovery audit documents exact diff review.
- VDI3805 live ceiling-module-fields evaluator SHA `819dbaa158c01743e75f251e0718bc15ba34e4018c19d97de6777d31b94c1518`; retained `.cache/f/lost/1797002025000-000011-g1-m05/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🌡️ceiling-module-fields/🦀️.rs`. Prior recovery audit confirms missing 710.31 and 710.32 match arms are the only difference from its then-live preimage.
- EN1997 GEO-F04 trace JSON has reverted to the older passive-resistance explanation while Rust retains the newer precautions. Reconcile JSON to the current Rust content; blindly regenerating Rust from JSON would lose the newer text. Current Rust SHA `9c7971bc1c23a15a93d3e5b965ef1499fe8e123e5b65108fb20630abff7397f9`.
- EN1993 C93-34 and V-609a authored files disappeared from live catalogue and trace, while solver, inputs and tests survived. Exact currently live and retained authored bytes plus hashes are bundled in `en1993-thermal-live-preimage.json`. The recovered lost cache directories are `1797002225922-000013-g1-m05` for catalogue and `1797006307774-000052-g1-m05` / `1797006307774-000029-g1-m05` for JSON / Rust trace.

No recovery was applied as the writer causing repeated regressions was still under investigation.


## Guarded reconciliation

The EN1993 catalogue and trace cohort, EN1998 catalogue and input cohort, EN1997 GEO-F04 JSON text, and VDI3805 record evaluator were reconciled against fresh matching before-images. Every before-image and candidate is preserved in `norm-reconcile-candidates-2026-12-13.json`; the EN1993 Rust trace count correction is recorded as a follow-up candidate. Only the two VDI match arms differed from its retained candidate. No DIN or graph files were changed.

Stock all-family trace run `20261213T025355753Z-68063-4vae9o` exited 0: all 15 families passed, including EN1993 183, EN1997 61, EN1998 86, DIN16798 30 and VDI3805 137. This validates static trace coherence, not Rust compilation or hosted editor behavior. Rust tests remain pending capacity.


The 137-row VDI result also concealed a lost VD-27-FUNCTION trace and evaluator. The exact retained cohort added only that trace and its declaration report, gated to a valid as-of month, July 2025 or later, and the current edition profile. Three live before-images and candidates were added to the same reversible bundle. A subsequent stock run `20261213T025533663Z-70037-s0safu` exited 0 with all 15 families green, including VDI3805 138 and EN1993 183.
