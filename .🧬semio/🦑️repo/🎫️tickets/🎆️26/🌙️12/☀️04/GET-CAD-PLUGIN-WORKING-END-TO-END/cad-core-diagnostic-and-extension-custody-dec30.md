# CAD core compiler diagnostics and extension custody

The failed registered core run `wznXMt4` processed 268 compiler units. Its machine-readable `r/units.json` records 266 exit-0 units and exactly two exit-1 units. The full ticket log and the retained native `r/report.md` agree on five Rust diagnostic occurrences across the two failing units.

| Unit | Diagnostics |
| --- | --- |
| `semio-s-artifact-stdio-gltf-model-snapshot-root` | E0282 and E0283 on the retained URI closure's result error type |
| `semio-s-artifact-cad-cad-interaction` | E0603 on the `EditProgress` import and E0624 at both progress calls |

There is no third compiler failure in the recorded run. Some downstream units could not run after those failures. The unit report cannot attest that they compile.

## Standard acceptance of an extension built from an earlier cut

The repository's ordinary registered browser identity carries `sourceCutDigest: null`. A release extension built from a retained prior cut can qualify against the replacement managed core cut if the entire published component source ledger also attests to that replacement.

1. Once the new cut is retained, run `production/verify-cad-published-model.ts <extension-id> <new-snapshot-root> <new-snapshot-sha> <extension-lock-sha> [expected-generation]` with the registered Bun runtime. Record the model generation and its source-tree digest from success.
2. That verifier checks the managed cut's identity before and after, package/workspace paths and lock bytes, and exact ledger equality against the new cut's rows. Nonnull rows must have the recorded SHA-256. Null rows must remain absent in both the cut rows and physical filesystem. The ledger paths are canonical, distinct, repository-relative and bound to the source-tree digest.
3. The registered model's release identity, WASI target, descriptor/Pack, raw bytes and receipt, host/guest contract, and model generation must all verify. The standard [adopter](production/adopt-cad-browser-module.ts) independently verifies the selected browser receipt, roster, descriptor/Pack/raw correspondence, canonical transpile binding and required module files before private copying. Supply the new cut and lock pin to that adopter as well. If a ledger row differs, use a newly built release for that extension.

None of the four original extension lockfiles lists either failing compiler unit or the edited CAD interaction commits crate. This supports offloading an old-cut extension compile concurrently with core recovery. It does not replace the per-file source ledger check for shared inputs. The old Energy run logged 738 reused units, zero linked/staged components and SIGINT. No current canonical release extension model head was found in the products partition. The transient candidate cut `ae8909392464` was seen sealed and then retired before a stable comparison. A complete matching published extension against the eventual replacement cut remains unverified.

Receipts `20261230T011717079Z-67652-zl4gts` (full diagnostic tally), `20261230T011727797Z-68449-p294wp` (canonical verifier and binding), `20261230T011742322Z-69250-23f7fc` (unit exit tally and Energy), `20261230T011839736Z-73073-qa0y49` (publication heads), and `20261230T011848384Z-73757-ulcev1` (lock membership). No compilation, source edit, or adoption ran.
