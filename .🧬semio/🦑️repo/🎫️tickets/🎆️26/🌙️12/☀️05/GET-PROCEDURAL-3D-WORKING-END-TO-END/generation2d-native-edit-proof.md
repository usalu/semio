# Generation2D Native Edit Proof Availability

The existing native composition receipt `20261216T034434276Z-45681-n3unq1` passed both `generation2d-example-export` tests. The geometry test installs the Draw extension and evaluates the bundled default snapshot, checking a 30 × 10 rectangle, 62 × 42 padded canvas, SVG path, PNG pixels, PDF header and DXF polyline. It never commits a width edit, undo, or redo, so it does not prove drawing output follows edits.

The recorded executable was `.cache/b/r/m/u/l/p691e9/debug/build/semio-s-composition-laws/0e6ba6e3bf57d58d/out/generation2d_example_export-0e6ba6e3bf57d58d`; that lane no longer exists. A read-only scan of the current native lane found no `generation2d_example_export` binary; `.cache/b/r/m/u/c/generation2d_example_export` is a 17-byte telemetry entry, not an executable. The partial scan across all `.cache` was interrupted after ten seconds and is not an exhaustive claim about unrelated caches. The original run logged 6,129 MB peak for this test final link. Current compilation would create a new binary and pass the managed Rust image admission; it is not an existing executable proof. The current lane contains some 2D library artifacts, but these do not supply a supported independently runnable test or bind a newly edited test to current sources.

No fixture or product changes were made because the requested executable verification route is not available under the no-gated-build constraint. When native admission is restored, extend `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-example-export/🦀️.rs` using the real mutation/commit owner, evaluate 30 → 31, assert padded widths 62 → 63 and decoded outline bounds, then exercise undo through its real owner if available. Run its registered `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path .../composition/Cargo.toml --test generation2d-example-export`; independent image/geometry decoding should check the edited dimensions. A direct mutation of a snapshot field would not prove the commit path.


## Prepared regression

The existing composition test now has `committed_width_edit_reaches_svg_composer`. It uses `Generation2dBuilder` associated `Snapshot` and `Mutation` types through the existing `ArtifactBuilder` trait, avoiding new dependencies. The committed `ArtifactStore::Apply` and bounded owner installation follow the 2D store fixture; the JSON shape follows its existing `ChangeSliderValue` wire witness, substituting 31 for 7.5. The bundled Demo identifies `slider` as Width and connects its number output to rectangle width. The test checks the starting 62 × 42 drawing, applies the change, then checks 63 × 42 and routes the snapshot DSL through the registered SVG composer; it checks one path, the 63 × 42 SVG page and a 31 path coordinate. An unchanged 30-unit result fails the changed page and coordinate assertions. The prior default geometry test establishes the original 30 × 10 rectangle. These are source-reviewed expectations, not a passed native or independent-oracle receipt.

Only `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-example-export/🦀️.rs` changed. No manifest or lock changes. Once the other Rust build releases its lane, run `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path ✏️s/🧑‍💻dev/🧩️composition/Cargo.toml --test generation2d-example-export committed_width_edit_reaches_svg_composer -- --exact`. This command is not yet executed and remains subject to managed capacity and native storage admission. Undo and an independent SVG parser remain unproven.


## Committed edit retirement failure

Managed suite `20261216T093229432Z-34120-dfo0q4` passed the two earlier tests but the new committed-width case panicked on an unretired neural dictionary. Exact backtrace `20261216T101331844Z-82922-6dkisz` identified `Generation2dDiff::apply` during the store dispatch replay fold. It replaced `*unpublished` with the applied clone, dropping the displaced snapshot and its inhabited widget dictionaries. This is a product commit-path defect, not an exporter assertion or fixture failure.

The 2D diff now uses the same `PreparedField::prepare` and `install` ownership path as its 3D counterpart. Installation retires the displaced snapshot through `Generation2dSnapshot::retire_cold`; failure retires the prepared scratch through the same callback. The existing committed-width composition test is the red regression. The fix has not yet been rebuilt or executed under native admission. Source review also identified a separate potential next failure: the SVG registry composer rebuilds an owned snapshot and drops it without retirement; its execution has not yet been reached and it is not changed here.


## Smaller store proof and SVG custody

The existing `semio-s-artifact-procedural-2d-io-text` unit `snapshot::tests::command_envelope_round_trip_holds_for_an_applied_operation` already opens a bounded 2D fixture store and applies a mutation, but its starter snapshot is not the Demo and does not establish this dictionary-drop case. Its snapshot test module and manifest already depend on the mutation constructor, 2D testkit, async test macro, and model. A focused new test there can open `default_snapshot()`, apply `semio_s_artifact_procedural_2d_mut_widgets::change_slider_value("slider", 31.0)`, assert the committed value, and close via the existing store fixture; no new dependencies are required. The registered command is `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.toml -p semio-s-artifact-procedural-2d-io-text --lib snapshot::tests::<new_name> -- --exact`. This is a proposed test, not an existing exact Demo receipt, and remains subject to resource admission.

The SVG registry custody concern is supported by source: `io_registry::rebuild_native_snapshot` returns an owned parsed `Generation2dSnapshot`; the SVG composer borrows it for serialization and then exits, without retiring it, including an early serialization error. Its concrete snapshot owner explicitly retires host and generation in `🧬️schema/📸️snapshot/🦀️.rs:26`, and existing 2D IO tests explicitly retire owned parsed snapshots. The affected composer path has not yet been reached in the native regression, and no SVG composer edit was made in this read-only audit.


## Focused store law and composer custody fix

Added `snapshot::tests::committed_demo_width_retires_displaced_projection` to the existing 2D text codec tests. It opens the real bundled Demo in the existing bounded store fixture, applies the real slider mutation, checks 30 → 31 and closes the store. Its exact focused target is the preceding command with that test name. The complete composition SVG test remains in place. Neither test has yet run since these changes.

The 2D SVG, PNG, JSON, DXF and separately composed PDF registry rows now preserve their serializer result, retire the owned reconstructed snapshot and then propagate its original result/error. The 3D TXT registry composer already uses the same ownership sequence and was not changed. No Cargo manifests, lockfiles, or production API changed. The previous native backtrace proves the diff bug; the composer custody fix follows the source ownership contract and remains unverified at runtime.


## Builder ownership audit

The 2D and 3D builders both replaced owned snapshots by assignment and returned errors while dropping the old builder. The 2D builder now wraps its snapshot in an option, retires it on builder drop, moves it out on successful build, and retires displaced snapshots plus consumed mutations and diffs on mutation/absorption. This also covers abandonment of builders created from snapshots, text and binary, and cleanup when absorb or build fails. Errors and public interfaces remain unchanged. The 3D builder has the analogous source pattern but was not changed.

Added the existing 2D IO unit `tests::builder_retires_demo_snapshot` using the real Demo, a slider mutation, an empty diff, a refused missing-widget removal and builder abandonment. Exact native validation remains pending; no build or runtime verdict is claimed. The focused text test name is `snapshot::tests::committed_demo_width_retires_displaced_projection`. Prior exact-binary diagnostic reached its ownership panic with `RUST_MIN_STACK=33554432`; this establishes enough stack to reach that failure, not a fully successful test or a universal minimum. The existing native test runner uses a larger 128 MiB stack where needed.


## 3D builder and analyzer twins

The 3D builder had the same owned snapshot replacements and error/abandonment drops as the 2D builder. Its mutation retirement owner additionally handles owned generation values; its existing `retire_cold` covers those variants. The 3D IO construction now mirrors the 2D guarded snapshot, mutation and diff retirement. The existing 3D incremental suite gains an authored hex-column witness for builder mutate, successful and refused absorb, and abandonment. The fixture has inhabited document layout and uses its height slider; it does not prove a running geometry evaluation.

The 2D and 3D derived analyzers also replaced a previously parsed owned snapshot when a later input succeeded. Both text and binary branches now retire the displaced snapshot before retaining the last successful one. Existing 2D IO and 3D incremental suites have two-input authored-source witnesses. Returned analysis parts keep their existing public ownership contract; the tests explicitly retire the returned snapshot.

Nightly rustfmt parsed the 2D IO owner/test and 3D IO owner/incremental suite from stdin in capacity run `20261216T103539433Z-95452-spbrtn` (all exit zero, formatted output discarded). This is syntax evidence only; no native compilation or execution was attempted. The 3D session-retirement owner was coordinated and was not edited.


## Smaller registry composition route

The 2D IO crate `semio-s-artifact-procedural-2d-io` has the public builder, registry, serializers, Demo text/model/mutations, Flow facade and kernel store dependencies needed to author most of the same store-to-SVG witness. Its `semio-plugin` dependency re-exports the framework async owner, so a separate async macro is not necessarily needed. However, the crate has no direct dependency on `semio-s-plugin-flow-draw`, and the 2D workspace lock has no Draw package. The real Demo needs `draw.shape.rect` and `draw.style.stroke`. Flow `install_builtin_flow_extensions` is an empty function, and the passing composition test explicitly links the Draw crate and installs its manifest. A fake operator, manual drawing handle or precomputed SVG would not exercise the requested chain.

A legitimate narrower integration target could add Draw as a test-only dependency to the 2D IO crate and refresh the 2D workspace lock under coordination, then reuse the existing store, Demo, mutation and registered composer witness. The resulting dependency closure and final-link memory are unmeasured, so it is a candidate, not an admitted alternative. No manifest, lock or test source was changed in this audit, and no Cargo command was started. The existing text store history test runs separately and does not by itself prove SVG output.

## Demo Undo and Redo

Focused native run `20261216T112959253Z-65566-ioeev8` compiled the current 2D text crate and passed `snapshot::tests::committed_demo_width_retires_displaced_projection` (1 passed, 16 filtered). The real bounded Demo store applies the slider change and dispatches Undo and Redo, asserting 30 → 31 → 30 → 31. This is native store history evidence; it does not by itself evaluate drawing geometry, invoke the SVG composer or run the browser.

## Edited SVG composition retry

After capacity coordination, real Draw/history/registered SVG composition run `20261216T120556908Z-80820-ar1xby` was admitted with 3,584 MiB plus managed compiler growth and uses lane `pdca38`. Before admission, fresh `df` recorded approximately 8.2 GiB available on the host and 10 GiB on the Rust mount (`20261216T120547327Z-80704-0p9hio`). The test is still building its dependencies; no SVG or test verdict is claimed. No dependency or lock changes were made.

The active composition lane is a live-source build, without an immutable source-origin receipt. A shared additive neural trait edit occurred during compilation, and a later neural evaluator Work-debit correction was applied after that evaluator crate had compiled. Any eventual result must be labeled pre-Work-debit and cannot validate the new neural correction. Flow/Draw/snapshot sources were held for this run.


## Narrow registered SVG integration target

The full composition test `20261216T120556908Z-80820-ar1xby` was stopped with the authorized SIGINT at 0.508 GiB Rust free, before the final test target linked; it terminated 130. The shared warm lane was retained and no test outcome exists for that run. It had consumed the evaluator before the later neural Work-debit edit, so it would not prove that later source.

A separate test binary now lives in Generation2D IO `🚪️io/🧪️tests/🖼️edited-svg/🦀️.rs`, registered as `edited-svg` by `🚪️io/📦️packages/🦀️rust/Cargo.toml`. It uses the actual Demo store and Apply/Undo/Redo, the actual linked Draw installer and manifest, and the actual registered SVG composer; it checks widths 62→63→62→63 and verifies the emitted path contains 31. The original full composition regression remains. The package-only dev dependencies are the existing workspace async macro and Draw via its local package path; no runtime dependency is introduced. TOML and paths were checked in `20261216T125431339Z-64304-28l0xm`, and rustfmt parsed the test in `20261216T125442340Z-64398-ig7oex`.

The relevant lock is `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock`, not `✏️s/Cargo.lock`. At initial preparation it had not been refreshed; the subsequent scoped lock outcome is recorded below. Neither a build nor test has been launched for the new target. Once storage recovery is measured and lock refresh is coordinated, the intended scoped command is `RUST_MIN_STACK=134217728 SEMIO_LANGUAGE=en repo capacity run --memory=3584 --jobs=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path '✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📦️packages/🦀️rust/Cargo.toml' --test edited-svg committed_width_edit_reaches_svg_composer -- --exact`. Its closure size, link memory and execution are not yet measured.


The Generation2D workspace lock was refreshed using offline metadata in `20261216T125524614Z-64900-vhe9fi`. Cargo added the Draw package and then exited 101 because the pre-existing `aes v0.9.4` dependency was not cached; it did not attempt network access. The pre/post semantic lock comparison `20261216T125537334Z-65073-mpvgyy` found exactly one added package, no removed packages or version changes, and only the two expected IO dev dependency edges. Offline `metadata --no-deps --locked` succeeded in `20261216T125550044Z-65199-59q9yb`; that limited check does not establish full offline resolution. No test build was started.
