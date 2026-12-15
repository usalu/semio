# Layout TypeScript suite: 6 failures fixed (2026-12-14)

## Root causes and fixes

1-3. Export source-policy tests ("delegates exact mutable original slots", "refuses unpaid-body-capacity", "refuses unsettled-construction").
Cause: `admit_original` in `editor/🎥️media-export-job-and-factories/🦀️.rs` had regressed. Its `if construction.settling()` branch re-ran `construction.built(... OriginalConstructionDemand{...}, || Err("already born"))`. That duplicated the paid-body-birth demand text (count 2 instead of 1) and dropped the `settle-construction` phase (count 0).
Fix: the branch is again `if construction.settling(){construction.settle(cx)?;return Ok(false)}`. `MediaConstruction::settle` exists in the framework and settles a ready frame left after the body was published. That is the intended design in the contract fixture. Phase order is unchanged. The export test file passes 22/22.

4-6. `runLayoutCanonicalTests`, `testLayoutDiffAlgebraOracle`, `verifyNestedRetainedWitnesses` (change-link-path/relinks fixture).
Cause: the Rust `ImageLinkPatch` carries `hash` and `state` (double option), and `ChangeLinkPath` diffs set hash to the original hash or "" and state to the original state or "missing". The TS side lagged behind in two places:
- `🔺️diff/🧮️diff-apply-and-algebra/🟦️.ts`: the link patch application ignored `hash` and `state`. It now applies `hash` via `sparse` and `state` via `own()`, so null means set to null, like `color_profile`.
- `🧬️mutations/⚙️evaluate/🟦️.ts`: `ChangeLinkPath` emitted only `{path}` and an inverse without `original`. It now emits `path`, `hash` (original hash or ""), and `state` (original state or "missing"). The inverse carries `original:{hash,state}`, mirroring `diff_change_link_path` and `inverse_change_link_path` in Rust.
No test was weakened. The golden diff and fixtures were already correct.

## Files changed
- ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎥️media-export-job-and-factories/🦀️.rs
- ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧮️diff-apply-and-algebra/🟦️.ts
- ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️evaluate/🟦️.ts

## Verification
`repo test-file` on the export test (22 pass) and on `🧪️tests/🔬️typescript-package-commands/behavior.test.ts` (39 pass, 0 fail). These two files hold all 6 failures. The full `repo run @semio-tech/layout-js:test` was not re-run (hours of memory queueing); run it to confirm.
