# IFC4 Official Sample Test Decomposition

The official sample law is in IFC4 any IO `🧪️tests/🔬️unit/🦀️.rs`, included by IFC `🧪️tests/🔬️io-laws/🦀️.rs` together with IFC2x3. It tests the actual IFC4 decoder and encoder using two checked-in official samples and neutral JSON byte/entity counts.

The existing `semio-s-artifact-stdio-ifc-4` owner package has `serde_json` in dev dependencies, belongs to the IFC workspace, and has no direct IFC4x3 or FEM dependency in its manifest. Its enclosing workspace does contain IFC4x3 and FEM members; graph resolution alone does not establish compile selection.

Extract only the sample test into a dedicated IFC4 IO test file, import that file from the existing unit module, and declare a named `[[test]]` target in the existing IFC4 owner manifest pointing to the same file. This retains the assembled IO laws and permits selection through `repo cargo --store=shared --configuration=prototype -- test --manifest-path <IFC/Cargo.toml> -p semio-s-artifact-stdio-ifc-4 --test <target> --locked`, subject to normal admitted storage, generated inputs and workspace lock/recipe authority. Confirm the selected graph excludes IFC4x3 and FEM and run the actual test before claiming the decomposition works.

The active captured source proof would change with either edit; no live source or manifest was changed and no compile was started.

## 11:02 Pacific applied and checked

The live IFC4 artifact now declares `ifc4_official_round_trip` with the exact two assertions moved into its IO owner. The existing Stdio BIM `ifc_round_trip` integration uses `include!` to keep the same unqualified libtest names and source assertions. The assembled `registered_surfaces` target remains in the composition. The shared source has a 140 UTF-16-unit absolute path on this checkout. No fixture or lockfile was changed. The write and independent byte, SHA and entity-count checks passed in `20261209T185912094Z-69573-pu89l9`.

IfcOpenShell 0.8.4.post1 parsed all three exact IFC4 fixtures and matched the committed counts 32, 26 and 52 (`20261209T190009640Z-70898-bv9iti`). A conservative tomllib path traversal included direct development dependencies and optional and platform dependency declarations. It found 580 local manifests and zero IFC4x3/FEM paths from the focused IFC4 owner, versus 702 local manifests and nine IFC4x3/FEM paths from the complete Stdio BIM package, with no missing local path in either (`20261209T190159114Z-73599-7tvn7q`). This is structural evidence, with Cargo feature resolution and both native harness verdicts pending.

A locked, offline native metadata request hit its initial subprocess timeout. Its replacement `20261209T190034945Z-71571-k87gfl` was verified live with no compiler child after 43 seconds. Neither result establishes a Cargo target verdict. No competing native compile was started while House waits.

## 11:05 Pacific both locked Cargo targets resolve

The ordinary native route queued 1,705 MB for the manifest-only metadata even with `--parallelism=1`. I cancelled both owned redundant requests before any Cargo child started. The installed read-only tool route `repo tools exec --light cargo -- metadata --no-deps --offline --locked --format-version 1 --manifest-path <manifest>` authenticated the command as a 512 MB tool query. Both IFC4 and Stdio targets appeared at their live expected paths with exit 0 (`20261209T190523194Z-77741-2yxs9j`). A separate locked resolved-graph request without `--no-deps` correctly reached the enforcing compiler and was refused because the short query route did not carry its store authorization (`20261209T190603985Z-78626-5imm8o`). The independent path traversal remains the available dependency-closure evidence. Native assertions remain unrun.
