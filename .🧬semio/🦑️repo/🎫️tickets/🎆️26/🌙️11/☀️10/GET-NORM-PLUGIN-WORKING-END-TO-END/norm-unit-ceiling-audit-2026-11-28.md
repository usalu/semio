# Norm Unit Ceiling Audit (2026-11-28)

## Audit

Source: `.cache/b/r/m/components/build-telemetry/units.jsonl` and `units-darwin-arm64.jsonl`, latest row per crate, target and crate types (any profile or source hash), via `norm-unit-audit.py` and the new law test. Library budget 1,536 MB, final 4,096 MB. The old repo-wide law missed these units: it ignores rows without `lines` and keys with a source hash (host test lib rows).

Above budget and not declared before this ticket (latest peak, MB):

| unit | wasm32 lib | host lib | cause / action |
|---|---|---|---|
| `en1993_mutations` | 3,668 | | flat 695-variant dispatch enum; **declared** (budget 4,035) |
| `en1998_mutations` | 2,046 | 2,109 | flat 361-variant enum; open |
| `en1998_diff` | 2,061 | 2,020 | **carved** into 4 row crates (unmeasured, see below) |
| `en1997_diff` | 1,642 | 1,666 | row carve script ready, not applied |
| `en1997_mutations` | 1,646 | | flat 207-variant enum; concrete-inverse pilot applied, unmeasured |
| `en1999_mutations` | 1,618 | 1,845 | open |
| `en1991_mutations` | | 1,759 | open |
| `en1998_model`, `en1999_diff` (host) | 1,571 / | 1,542 | marginal; open |
| 14 hub app crates (`semio_hub_norm_*_editor/_viewer`, 1,582 to 1,870) | | | one app per crate: **declared as family `norm-hub-apps`** (1,870, budget 2,057) |
| `semio_hub_norm_eurocode` | 1,645 | | **declared** (budget 1,810) |
| `semio_hub_norm_component` final | 4,775 | | stale thin-LTO row (11-24); lean row policy applied since, unmeasured |

Resolved and removed from the list: `semio_hub_norm_energy` (1,486 now), din18599 editor/viewer own entries (now in the family). Finals eurocode (3,804), structural (3,352), materials (3,763) are under 4,096.

## Findings

Peak scales about 4.5 to 5.7 MB per variant of the flat `dsl::Mutations` aggregate (en1995 206 variants 925, en1991 326 1,416, en1998 361 2,046, en1993 695 3,668). Per-variant cost is the derive expansion (about 15 trait arms, `From`, registration, plus ToValue/FromValue/RetireOwned/CanonicalJsonTree/RetainedClone). No crate split reduces it while the enum is flat: trait impls must live with the enum. The real cure is grouped dispatch in the derive (group enums per owner crate, flat wire tags kept), designed in `en1995-mutations-memory-boundary-2026-11-25.md`, not implemented. Concrete inverse extraction (en1995 precedent) gives about 10 to 25 percent.

## Done

- `🏔️`-side guard: `latestUnitObservationsV1` in the admission `🟦️.ts` and two tests in `🧪️tests/🧢️unit-ceiling/🟦️.ts` (helper test, and "Law: every norm unit ..." reading both ledgers, failing on undeclared exceeders, on declared units above their budget, and on declarations that fit again). It currently fails and names the open set above.
- Carving list (`🧬️schema/🔣️.json`): added `en1993_mutations`, `hub_norm_eurocode`, family `norm-hub-apps`; removed `hub_norm_energy` and the two din18599 entries.
- `en1998_diff` carved into `🧱️rows/{🏢️buildings,🌉️bridges,⛰️geotechnical,🏭️assets}` (scripts `norm-diff-rows-carve.py`, `norm-diff-rows-lib.py`, `norm-plumb.py`, `norm-lock-edit.py`, `norm-plumb-en1998-diff.py`); explicit re-exports; workspace members and deps, `script.ts`, build-owners, four lockfiles (hub and bridge without serde as for en1991).
- en1997: 207 inverse files plus leaves rewritten to concrete `Option` form (`norm-inverse-concretize.py`; dry run passes for en1991, en1993, en1998, en1999 too).

## Not verified

Both measurement builds (en1997 mutations, en1998 diff) were cancelled by me at the coordinator's request after the host was contended and a concurrent framework edit broke `semio-framework-value-factory` (`cold_field` missing in `retirement`). Nothing compiled: the en1998 diff carve and the en1997 inverse rewrite are unbuilt, and no new peak was measured. Retry one at a time: `repo capacity run --memory=2400 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- build --offline --locked --target wasm32-wasip2 -p semio-s-artifact-norm-en1998-diff` from the en1998 workspace (expected rows under about 850 MB each), then en1997 mutations (compare with 1,646).

## Next

1. Measure the two above, then apply the en1997 diff carve (groups foundations, retention, ground in `norm-diff-rows-carve.py`, needs a `norm-plumb-*` call like en1998).
2. Apply concrete-inverse extraction to en1991, en1998, en1999, en1993 only if the en1997 pilot shows a gain; declare what stays above 1,536 with measured peaks.
3. Implement grouped dispatch in the `Mutations` derive for en1993 and en1998.
4. Remeasure `semio_hub_norm_component` final on its next lean publication.

## Update (after the coordinator's reply)

- Grouped dispatch is taken over by agent a24166d977ff4b985 (en1993, en1998, en1999, en1991 mutations). I touch none of them. My `en1993_mutations` entry in the carving list is a stopgap to remove when it fits.
- en1997 inverse rewrite **compiles** (all 207 leaves and the dispatcher built, wasm32-wasip2 prototype, one worker). Measured `semio_s_artifact_norm_en1997_mutations` peak: **1,493 MB** (was 1,646), under 1,536 with 43 MB margin. Kept.
- en1997 diff carve **applied** (`🧱️rows/{🏗️foundations,🧱️retention,🪨️ground}`; manifests, workspace, script.ts, build-owners, four lockfiles). Unbuilt.
- Sequential measurement `🗑️generated/norm-unit-ceiling/chain.sh` (en1998 diff, then en1997 diff) is queued behind other capacity commands; logs `en1998-diff.log`, `en1997-diff.log` (rc line at the end). Peaks are read from `units-darwin-arm64.jsonl` rows of the new crates.
- Not started: `en1998_model` and `en1999_diff` (host 1,542 MB), `semio_hub_norm_component` lean final remeasure. Delete `🗑️generated` when done.

## Final update (measurements)

All peaks from `units-darwin-arm64.jsonl`, one build at a time through `repo capacity run --memory=2400 --cpu=1` (scripts `norm-diff-measure-chain.sh`, `norm-diff-measure-chain-host.sh`).

| unit | wasm32 lib | host lib | before |
|---|---|---|---|
| `en1997_mutations` (concrete inverse kept) | 1,493 | | 1,646 |
| `en1998_diff` residual | 387 | 476 | 2,061 / 2,020 |
| `en1998_diff_rows_buildings` / `bridges` / `geotechnical` / `assets` / `loads` | 849 / 720 / 687 / 687 / 389 | 954 / 813 / 759 / 764 / 476 | |
| `en1997_diff` residual | 382 | 452 | 1,642 / 1,666 |
| `en1997_diff_rows_ground` / `foundations` / `retention` | 758 / 724 / 687 | 838 / 812 / 799 | |
| `en1998_model` | 1,318 (1,242 on the first run) | 1,383 | 1,571 |
| `en1999_diff` | 1,255 | 1,290 | 1,542 host |

- The en1998 carve first failed to compile: `Storey`, `Bridge`, `Tower` rows nest `En1998VariableActionDelta`, which sat in `assets`. Fixed by a fifth crate `semio-s-artifact-norm-en1998-diff-rows-loads` (`norm-en1998-diff-loads.py`) that the three dependents import explicitly.
- `en1998_model` and `en1999_diff` are under 1,536 MB with margin on both profiles (latest rows), so no carve or declaration: the earlier 1,571 and 1,542 were noise. `norm-model-rows-carve.py` (a ready 5-crate model carve) is kept unapplied.
- Residual norm exceeders in the law (`Law: every norm unit ...`): `en1998_mutations` (2,109 host, 2,046), `en1999_mutations` (1,795 host, 1,558), `en1991_mutations` (1,759 host): owned by the grouped-dispatch agent; `semio_hub_norm_component` final (stale 4,775, the publication chain remeasures it under the lean row). `en1993_mutations` is declared (stopgap, remove when grouped dispatch fits it).
- Generated logs deleted.
