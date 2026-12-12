# Lane BN2: replica-native test compile + boundary re-sweep (12/12)

## Done
- Job 1: `🔁️replica/🔄️native/📤️publication/🧪️tests/🦀️.rs` used `binary(...)` which lives in the parent module and is not reached by `use super::*`; added `use super::super::binary;`. Also dropped the unused `directory` import in `📤️publication/🦀️.rs` (warning from the test build).
- Job 2: IN7's over-limit list was measured over all 8516 manifests including ticket folders and the hub snapshot `.🧬semio/🌐hub/s14-u6-base2` (+ s14-sh2-overlay, s15-ex1-backup). Re-swept the 5379 manifests outside `.🧬semio/` with the same `limitsMeasureCrateV1` method (kinds lib/bin/build): **no workspace crate is over the limit.**
  - semio-framework-pack (real, `🔨️modules/🎒️pack/📦️packages/🦀️rust`): 7 files, 19784 bytes, 291 lines (the 267026 B figure was the ticket copy `pack-error-producer-proposal`).
  - semio-framework-core: no crate of that name in the workspace; only ticket copies (`ws-b-iso/framework/core/rs`, etc.).
  - pdf-next-scaffold: only `PDF-ARTIFACT-SPEC-COMPLETE/🧪️next-crate` (ticket).
  - semio-hub (`🌎️hub/📦️packages/🦀️rust`): 3 files, 41442 bytes, 658 lines.
  - semio-s-artifact-stdio-* (real, under `✏️s/🔌️plugins/🗄️stdio`): e.g. bcf 1 file 4781 B; the over-limit figures (bcf 35 files/243 KB, dwg, gltf, semio, pdf ...) belong to the stale hub snapshot copies, which nobody builds.
  - Highest real crates (<100 %, no action): flow-host-session 99.7 %, brep-engine 99.7 %, host-guest-runtime 99.6 %, io-base64 100 % of its own 32 KiB/4-file limit, xlsx-base-model 100 % of 4000 lines (exactly 4000 active lines; at the limit, not over).
- No splits were made: nothing to split; no limits raised.

## Verified-by
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-replica-native --lib`: 10 passed, 0 failed (exit 0).
- Sweep output: `🗑️generated/bn2-sweep-out.txt` (script `🗑️generated/bn2-sweep.ts`, `bn2-measure.ts`).

## Not done / caveats
- semio-s-artifact-stdio-xlsx-base-model sits at exactly 4000 active lines (frac 1.00, not over); a one-line growth would refuse it. Candidate for a later split, not blocking.
- The sweep measured lib/bin/build entries only; test entries were not re-measured for the near-limit crates.
- Hub snapshot/ticket copies are not cleaned up (not mine).
