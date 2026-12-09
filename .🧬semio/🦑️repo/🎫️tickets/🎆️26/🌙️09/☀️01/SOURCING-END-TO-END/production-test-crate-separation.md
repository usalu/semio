# Production / Test Crate Separation

## Finding
- Across the repository a carve convention names production components `*-tests` and parks them under `🧪️tests/🔬️unit/📦️packages/🦀️rust`: the "tests" package mounts the artifact root's production sources (io components, editor, viewer, codecs, composer registry) next to `#[cfg(test)]` mounts. Production crates then depend on these packages non-dev.
- `production-closure-test-scan.py <crate dir>` walks non-dev, non-optional path dependencies (workspace deps resolved) and lists reachable test-named packages. `scan-test-dependencies.py .` lists every non-dev manifest edge to a test-named package: 793 edges (114 distinct packages, 543 under `✏️s/🔌️plugins`; 228 of the rows are ticket-folder Cargo.toml copies and are not real edges). A repository-wide fix needs the carve generator changed, not hand edits.

## Done: stdio json
- New production crate `semio-s-artifact-stdio-json-io` at `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🚪️io/📦️packages/🦀️rust`. Owns what the root `semio-s-artifact-stdio-json` consumed from the tests package: `ARTIFACT_DEFINITION_SCHEMA`, `definition`, `formats`, `native_codec(s)`, `contribution`, `artifact_kind`, `assembly`, `declaration`, `pilot_*`, `io_registry`, and the base / geojson / i-json io component mounts (`standards::v_rfc8259::subsets::*::io`). Its own `#[cfg(test)]` component unit tests (`🧪️tests/🔬️derived-*-unit`) run in this crate; dev-dependencies trimmed to async-macros, os-kernel (protocol-laws, mutation-testing), plugin (artifact-app-testing), stdio-contract (testing), value-native-owned.
- `semio-s-artifact-stdio-json-tests` keeps only test mounts (geojson vector tests, mutation tests) and re-exports the io crate (`pub use ...-json-io::standards::...::io`) so the mounted tests keep their `crate::` paths. It is a leaf test package now: no production crate depends on it.
- `semio-s-artifact-stdio-json` (`Cargo.toml`, `🦀️.rs`) depends on and re-exports from `-json-io`. Registered in the json workspace members, `📋️build-owners.json` and the json package `📜️script.ts` package list.
- Hub, plugins and bridges depend on `semio-s-artifact-stdio-json` only, so no manifest outside the json tree changed; only lockfiles did.

## Done: sourcing hub trim
- `semio-hub-sourcing` (`🌎️hub/🧩️compositions/🪵️sourcing/📦️packages/🦀️rust/Cargo.toml`) dropped `semio-s-artifact-stdio-obj`, `-png`, `-stl`, `-txt`: no Rust path, test or descriptor of the crate names them (rg over the composition tree finds none). Closure of `semio-hub-sourcing-component` (non-dev, non-optional path deps): 737 -> 711 crates; the png and txt test packages left the closure with them.

## Curation: heavy stdio features (analysis)
- Curation code paths that use the stdio family: `semio_s_artifact_stdio_semio{,_base,_kit}` (snapshot, domain, app members, viewer), `semio_s_artifact_stdio_json` (rfc8259 import/export deserializers and `sourcing-app` JSON export at `🧩️sourcing-app/🦀️.rs:144`), `semio_s_artifact_stdio_zip` (zip import/export, io registry entries `🚪️io/🦀️.rs:36-37`).
- zip and json are declared product contract of the plugin, not incidental: `artifact_kind()` lists `stdio.json` and `stdio.zip` in `export_stdio_kinds` / `import_stdio_kinds`, `definition()` carries the `composer.zip` and `composer.json` capability rows, and the component manifest `🧩️component/🔣️.json` lists the zip and json `ioEntries`. The main `sourcing` component therefore uses both; gating them off would change its declared contract, so they are not made optional for it.
- Not used by the main component: stdio obj / png / stl / txt (removed above). No curation crate names them.
- Not done: a `zip` cargo feature for non-plugin consumers (mutation bridge needs only `SourcingMutation` descriptors). It would span curation root `🦀️.rs:101,113`, the domain mirror (`zip` modules at lines 61 and 106), `🚪️io/🦀️.rs`, descriptors in `🏅️standards/🔖️1/🦀️.rs` and the curation `-tests` carve; defer until the carve split below exists.

## Remaining test-named non-dev dependencies in the sourcing closure
- `semio-s-artifact-sourcing-curation` -> `semio-s-artifact-sourcing-curation-tests` (curation root mounts its `io::*`, domain, examples).
- `semio-s-artifact-stdio-deflate` -> `semio-s-artifact-stdio-deflate-tests`.
- `semio-s-artifact-stdio-xml` / `-xml-schema-2` -> `semio-s-artifact-stdio-xml-tests`, `-xml-tests-2`.
- Same recipe as json applies (new production twin with `cfg(test)` mounts stripped and `#[path]` re-based, tests carve re-exports the twin, parent repoints). Each has a different mirror shape (editor/viewer mounts in deflate and curation, no mirror dir in xml), so they were not mechanised.
- Everything else in the 793-edge inventory is outside the sourcing closure.

## Lockfiles
- Regeneration through `repo` was not possible: `repo cargo` and `repo tools exec --light cargo` fail on non-root manifests ("Cargo workspace path escapes repository", "Original compiler ingress requires the repository launcher"), `repo run`/`repo test-rust` fail loading the build tool (`memorySafetyActiveV1` export missing in the warden module, concurrent edit by another agent). `repo dependencies lock` handles package-manager locks, not Cargo.
- Fallback: `relock-json-io.py` (this folder) renames the `-json-tests` lock package to `-json-io` in 67 dependent lockfiles (+ hub already carries it) and re-sorts the `semio-s-artifact-stdio-json` dependency list; `--member` mode adds the io package next to the retained tests package in the json workspace lock. All dependency names in the 69 lockfiles resolve (one pre-existing dangling `semio-s-plugin-wfc-engine-oracle` in the wfc bridge lock is unrelated).

| lock | before | after |
| --- | --- | --- |
| json workspace | 602 | 603 (+ `-json-io` member) |
| hub | 4916 | 4916 (tests package renamed to io) |
| sourcing curation | 806 | 806 |
| sourcing bridge | 779 | 779 |
| 68 dependent locks, sum | 74490 | 74491 |

## Tests
- Not run: the build tools above were broken for the whole session (see Lockfiles). Static checks only: manifests, `#[path]` re-basing and lock consistency.
- To run when the tools recover: `repo cargo --store=isolated --configuration=prototype -- test --offline -p semio-s-artifact-stdio-json-io -p semio-s-artifact-stdio-json-tests -p semio-s-artifact-stdio-json` in the json workspace (geojson vectors with the `geojson` oracle live in the tests package; component unit tests in the io package), then `repo run @semio-tech/stdio-json-rs:check` and the hub sourcing component `:test`.
