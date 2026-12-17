# WGPU Raster Index Extraction

The shared source is changing during inspection. The raster-source parser now has a production `SharedUtf8` route and gates its old indexed-lane route under tests. The surfaces owner imports `semio-ui-wgpu-raster-index`; both that crate manifest and the declared `🧱️roster/🦀️.rs` are still absent. The referenced `🧪️tests/🔣️mounted-roster.json` is absent as well.

The real renderer pending-raster surface retains `MountedRasterRoster`, checks its length and pays its cancel/close before retiring the surface. The authored roster tests require identity-bound shared source and generation, a multi-turn paid backing birth with denied-grant stability, parser completion, paid row access, interrupted birth cancellation and retirement before reuse. These tests establish obligations, not the missing allocation/cleanup implementation. No stub, manifest, guessed fixture or overlapping production edit was added while the peer extraction is in flight. The workspace remains blocked until its actual crate and roster closure arrive and compile.

The missing mounted-roster neutral fixture is now present: two ordered rows, one URI containing escaped slashes, and a replacement with identical bytes so the real test exercises allocation identity instead of content inequality. An independent Bun/SQLite JSON test passed four assertions on parsed rows, unique keys, escaped wire and same-byte replacement. This validates the fixture only; the Rust roster test and production owner remain blocked by missing roster source and crate manifest.

## Crate declaration and FIFO fixture

The raster index now has its actual Cargo package manifest at the path already named by the surface owner. Its three normal dependencies match production imports; explicit test dependencies are listed and the library test target remains enabled. All dependency paths and workspace root exist; `cargo metadata --no-deps` and `repo limits` for the manifest passed. No parent member or lock was changed. This does not establish a Rust build: `🧱️roster/🦀️.rs` remains absent.

The existing `#[cfg(test)]` original indexed-lane tests still refer to `super::paged_checkpoint`, which is not mounted inside the new standalone crate. Their original range fixture exists. The next extraction must put those exact tests under the original surface owner or provide a real dependency-owned test harness; merely disabling them would lose original-lane coverage.

The separately landed decode manifest, library and direct dependency paths exist. `raster-fifo-oracle.py` independently replayed all 16 authored queue-fixture transitions with SQLite, including checkout, handback and stale tokens. This checks fixture semantics only; no Rust compile or native mounted rendering is claimed.

## Peer roster and public integration target

The peer subsequently supplied `🧱️roster/🦀️.rs`, and revised its manifest to disable the library unit test target. An explicit `roster-public` integration target now tests the actual exported roster against the neutral same-bytes replacement fixture, paid row access, cancellation, and both incomplete-birth cuts. Cargo no-deps metadata reports the integration target enabled. Its Rust tests were not run while the separate native compiler grant is active; the independent fixture SQLite test remains passed.

The authored original `IndexedLane` tests remain in their original files but are not executed: the current surface resource owner no longer declares `paged_checkpoint` or the former nested raster parser. Preserving that coverage requires an actual surface test harness mounting the authenticated checkpoint tree and its original dependencies. The new shared-source roster integration does not substitute for it.

A further public regression now checks a denied final parser-birth turn with one item credit. `RasterSourcesParser::birth_shared` requires two items and two work units, but the peer roster currently returns a plain zero-needed turn on denial. The regression requires the true item requirement to be reported; it is expected to fail until the owner is corrected and has not run. Earlier allocation and preparation denials likewise return no turn-level quote.

## Birth credit reporting

The roster now returns its complete phase-specific item, copy, depth and work requirements on denied birth. Backing capacity remains available from `birth_demand`. The parser phase reports two items and two work units, matching the original SharedUtf8 lease plus parser move; the earlier allocation/preparation phases report one each. The neutral `birth-credit.json` fixture covers all three phases, one-item and one-work parser denial, and the Rust public target tests retry with exact reported credits and then paid close. The independent SQLite fixture law passed eight assertions, and `repo limits` passed both changed Rust files.

`repo test-file --dry-run` selects the exact managed `semio-ui-wgpu-raster-index --test roster-public` target. It has not been run: current capacity shows an active 2048 MB MCP staging grant, a 2362 MB dependency job, and an existing Cargo request short by 2459 MB. No Rust success or source execution is claimed.

## Original indexed-lane test harness

`🧪️tests/original-lane.rs` now mounts the actual `📄️paged-checkpoint/🦀️.rs` and `📄️raster-sources/🦀️.rs` as sibling modules, restoring the authored `super::paged_checkpoint` relationships and their existing inline tests without a duplicate implementation. The raster-index manifest declares `original-lane` as a separate enabled integration target and adds only its test dependencies: value testkit, original source-turn, UI retained-tree, scene, world-resources and UI contract; JSON core/member-index remain normal dependencies. Existing `roster-public` remains enabled. All dependency paths exist and framework `cargo metadata --no-deps` lists both test targets.

`repo limits` now reports the framework lock’s raster-index member is stale after adding test dependencies. No shared lock rewrite or compiler run was started while registry and native staging work are active. Therefore the source harness is not yet typechecked or executed; its nested authored tests and fixture semantics remain to be verified through the managed gate after lock recovery.
