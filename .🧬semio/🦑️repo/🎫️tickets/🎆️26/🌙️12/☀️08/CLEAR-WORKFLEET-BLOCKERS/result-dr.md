# Lane DR: dashboard registry test-file (12/10)

Result: `repo test-file 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🎮️registry/🟦️.ts` is green: executed=26 passed=26 parity=13/13 (run 20261210T065850191Z-18269-4ozc1g).

## Done (all under 🎛️dashboard)
Causes found, each real, none a TS/Rust divergence of the registry itself:
1. Oracle `graphFile` was `relative(repo, buildGraphPathV1(repo))`; in a snapshot lane the cache resolves to the live root (machinePathV1), so it became `../../../Documents/semio/.cache/...`. Now `fixture.publication.path`; `publicationAuthority` asserts the library path relative to the private `root` instead. (🧪️tests/🎮️registry/🟦️.ts)
2. The expect shim had no sync `toThrow` (used by `authoredCatalog`), which errored every scenario ("admission closed" cascade). Added.
3. Feature declared fixtures only as `shared://` for launches/axes; Rust reads `shared://🎮️registry/🏗️workspace.json` which the plan did not contain ("not part of this plan"). Feature header now names it as `shared://`.
4. Rust adapter had no subject for the two newer scenarios (aliases, catalogue publication). Registered real subjects: new public seam `fold_projects` in 📚️inventory/🦀️.rs (the unit test `graph_aliases_follow_manifest_ownership` uses it too) and `start_projected` for publication. Both match the SQLite oracle.
5. Work-dir names exceeded the 256 UTF-16 limit of ticket paths (`axes-by-verb`, `playground` failed): Rust workspaces use 3-letter dirs now.
6. Absolute data dirs (`S_DATA_DIR`, `OS_HUB_DATA`, ...) differ by role work dir: both projections now strip the workspace root prefix from env values.
7. Oracle FIXED_REPO / tickets list lacked `repo:ticket.open` (offered by the Rust registry, declared in command-identity and the journeys schema): added.
8. Oracle `processAxes`: `selected` could be `undefined` (scope without verbs/all) -> `Boolean(...)`.
9. Rust `process_axes` accepted-scope probe now writes an empty catalog like the other cases (catalog is required by `discover`).
10. `portClashesInCargo` used `git ls-files` in the lane (no `.git`, 0 files): lists from `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` when set, filtered to files present in the lane. Verified on the live tree: 100 playground ports, no clashes.

## Scenario description lines
Kept as `#` comments. No other `.feature` under the repo module tree uses a scenario description (checked), so the checker is not the outlier. The scenario descriptions were not what caused the parity failures. The tag `@implementation-typescript` does not opt a scenario out of the Rust subject (inert here), hence the real Rust subjects.

## Verified by
`repo test-file` as above (green); `bun build --no-bundle` parses the TS; `repo cargo check -p semio-framework-repo-dashboard-inventory --lib` exit 0.

## Follow-up (coordinator request)
- Fixed `🎮️registry/🧪️tests/🔬️unit/🦀️.rs` `every_scenario_of_the_registry_feature_is_proved_by_a_test_of_this_file`: feature path is now `🧪️tests/🎮️registry/🥒️.feature`; the scenario-proof table lists all 13 current scenarios and their proving tests, searched in this file and the inventory unit file (aliases and catalogue publication are proved there).
- `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-dashboard-inventory`: exit 0, 61 passed, 0 failed, including `graph_aliases_follow_manifest_ownership`, `unchanged_catalogue_keeps_the_projection_across_discovery` and the proof-table test. The scenario-to-test mapping for "Semio has only the dashboard verbs" (`verbs_come_from_the_leading_word_with_a_fallback`) is the closest existing unit test, not an exact twin.

## Notes
- A peer half-edit (`measurePhysicalVolumeV1` export missing in unit-cache gc, 🔮️growth) blocked test-file ~07:20-07:35; gone afterwards.
