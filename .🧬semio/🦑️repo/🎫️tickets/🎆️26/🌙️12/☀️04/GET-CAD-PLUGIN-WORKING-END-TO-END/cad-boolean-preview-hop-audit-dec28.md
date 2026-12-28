# Boolean Union preview hop audit

## Native result lifecycle

`🎮️commands/🔮️preview-result/🦀️.rs:61-82` acknowledges each hop, reattaches the session scene/result, advances one bounded slice, schedules one next `previewResult` effect while working, and marks the owning window body dirty when settled. The effect carries `delay_ms: 0`; I found no native fixed delay or hop suppression in this sequence.

The engine test `⚙️engine/🕹️interaction/🧪️tests/🔮️results/🦀️.rs:100-149` exercises Boolean Union in the selection state before confirmation with two overlapping 2×2×2 boxes. The pre-confirm result settles to `ready`, reports volume 15, lists both consumed operands, then confirmation takes the same computed replacement. This validates the result slot and engine path, though that unit test calls the slice runner directly rather than invoking the app `previewResult` command.

## Concrete display and progress limits

`⚙️engine/🕹️interaction/🖼️display/🦀️.rs:285-289` maps the interaction result to `session.result.lines()` and emits an `Element::Outline`. The native interaction result surface exposes outline segments and readout figures, not a shaded result mesh. If “real result” means a rendered solid body, the current result display cannot provide it; it can only show result wire edges and readouts.

There is also a progress visibility gap: `preview_result::progressed` only changes when `EditJob::progress()` returns a kernel job fraction. In `⚙️engine/🕹️interaction/🧮️edits/🦀️.rs:331-358`, Boolean Union first loads operand solids and computes their volumes in `Work::Boolean`, before a B-rep operation exists. Those setup slices can keep the generic Boolean Union preview on screen without increasing visible progress. This does not establish a broken hop loop.

If the exact browser case has no result outline or result readout after it reports ready, the remaining fault is at the app-level effect/renderer bridge rather than this native hop loop. No source was changed and no browser or compiler was run for this audit.


## Follow-up: scene publication and imported STEP failure

The concern that render loses the attached result is disproved by current live source. `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` calls `attach_result(&mut view.runtime, doc, view_state)` in `render_body` (271–272); the helper resolves `view_state.window_id` and attaches that window’s result slot. `🎭️modes/✏️edit/🦀️.rs::world_scene_for_pane` (646–657) obtains `preview_viewport(session, terminology)`, applies `preview_to_world`, then serializes items to `scene.engagement_preview_json`. `⚙️engine/🕹️interaction/🖼️display/🦀️.rs` maps a `DisplayItemSpec::Result` through `session.result.lines()` and converts each outline polyline segment to preview `segment` items (285–288, 582). No dropped-result seam is apparent if the slot is ready and the pane/window match.

Exact old-guest run `20261228T052012300Z-94661-alut4x` adds stronger evidence: after trusted Enter with both imported STEP solids A/B selected, it reports `Rejected: this shape cannot be built: change a point or a value`; both operands remain and the scene is unchanged. This maps to `RefusalReason::Kernel` in `⚙️engine/🕹️interaction/🚫️refusal/🦀️.rs:53`, making a kernel refusal the leading diagnosis rather than a host hop or slot mismatch.

Live edit execution loads selected objects through `scene.get().solid_operands(...)`, obtains volume, then for a two-operand union calls `BrepOperation::Fuse` (`⚙️engine/🕹️interaction/🧮️edits/🦀️.rs:331–358`). Existing result regression `⚙️engine/🕹️interaction/🧪️tests/🔮️results/🦀️.rs:95–149` covers overlapping authored primitive boxes only (volume 15, ready result lines, and same commit output); it does not cover imported STEP B-reps.

**Next discriminating check:** reuse the exact saved STEP fixture/import path that yielded A/B and run `solid.union` through synchronous commit and sliced preview with identical handles. Capture the precise `BrepOperation::Fuse` admission/step error before generic `RefusalReason::Kernel` translation, and assert the ready result viewport contains `result`/`segment` items for that exact window. Compare against primitive boxes in the same process. This distinguishes imported-handle kernel incompatibility from preview publication loss without relying on browser timing. The run log is a historical pinned guest; the live forwarding assessment above is source-only and does not claim the pinned guest contains the current path.


## Pre-confirmation refusal

The pinned diagnostic release `5572feb2965e` with CAD core SHA-256 `f55fec47c591c9fbd797a1618a8b1992c9334073c1d70254196127739f199388` did not show a refusal for an exact one-operand union until confirmation. Browser baseline `20261228T052354631Z-6181-3d7eks` exercised the trusted native action, showed the tool prompt, and timed out waiting for the refusal without ever pressing Enter.

The current interaction engine reads the refusal directly from the exact finished preview keyed to the current request. The owning window already displays the localized step refusal through its existing status pipeline. A refused direct input remains higher priority. The native regression checks both locales and removes the notice when the second operand is admitted. Production browser qualification checks the visible Shape tool refusal and its unchanged scene before moving to the independent two-operand witness.

The two-operand older-guest failure is separate. Browser traces `20261228T051855457Z-84460-vet9pc` and `20261228T052223935Z-2231-t7o0es` show genuine continuations both ways. Trusted Enter returned the localized kernel refusal and left both exact operands intact. Neither trace supplies the kernel's detailed native error. Fresh native build and browser verification remain pending.


## Imported STEP regression added

Added the imported STEP regression to the existing editor integration import suite at `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📥️import-and-progress/🦀️.rs`, using its normal IO and interaction dependencies. It calls CAD’s `decode_cad_import_objects(CadImportFormat::Step, ...)`, stores the imported `SemioBrepSnapshot` values as owned geometry, resolves the scene’s actual `solid_operands`, checks both input volumes, runs a direct fuse, then exercises the exact interaction result slot/sliced preview and confirms that the previewed B-rep consumes A/B. The authored fixture hashes match the prior independent OCCT payload hashes: A `0b398acca3f31e0756e663335697d1808fa9042cf93ba34aa5a6490fcc9cb319` (15,491 bytes), B `15e45c15c07d716719ea4d9b2047c06f8d82ae7d6a5a82c6bbf4384a79698b24` (15,695 bytes).

No Cargo test/build was started. Repo rustfmt and parse-only rustc requests both waited behind Cargo capacity and were cancelled before admission; syntax/compile and runtime status remain unverified. All touched source and fixture paths are under 181 UTF-16 code units.

The repository Rust compiler parsed the imported STEP integration test and updated outline module in `20261228T053730116Z-42859-cb0pzm`. This was a syntax check. The native integration test still needs the full Cargo build. The exact browser gate's visible one-operand status locator rejected the diagnostic release in `20261228T052548462Z-12103-9wlqua`.

## Operand-loading progress

Boolean preview now reports completed and total solid loads while preparing operands. The Shape tool status uses the existing engagement status in English and German. The current count comes from admitted solids. Native kernel operation percentages continue to describe kernel work. The refresh gate coalesces large batches to the same twenty progress increments used for kernel updates. The previous status is superseded by a settled refusal or exact outline.

The regression steps the two-box union job and checks zero, one and two loaded solids before the kernel starts. Rust parsed the updated modules and regression in `20261228T054022137Z-51140-9w9cr5`. Full Cargo and browser verification remain pending.


## Final bounded API audit

Reviewed current edit progress, result slots/records, the new interaction result regression, lazy owned-scene computation and the editor integration STEP test. The suspected loading-count scaling issue was a false alarm: `progressed()` stores a bucket only to decide whether to rerender; `attach()` computes the visible record directly from `slot.job.progress()` (`🔮️result/🦀️.rs:275–283`), and `computing()` maps the raw LoadingSolids counts to `solidsLoaded`/`solidCount` (`313–322`). The slot bucket is not another status consumer.

The lazy scene provider is memoized per edit slice by `SceneSource::Built::OnceCell`, so each operand-loading step in that slice shares one `CommitScene`; subsequent kernel slices reconstruct after the previous scene lease is dropped. The owned-topology branch in `pane_world_solids_of` uses the B-rep snapshot when available and intentionally refuses to invent typology solids when only an unavailable owned-mesh marker remains; the geometry-media regression pins this behavior. Result phase/test APIs and direct dependencies are present in the interaction package manifest. The integration fixture include path resolves from `editor/🧪tests/📥import-and-progress` to the new `🚪io/🧪tests/🧫fixtures/step-union` files, and no new manifest or lock entry is needed. No additional actionable type/API defect found in this bounded pass.

An attempted authored-box control in the same pinned guest did not reach Boolean Union. A minimal modelspace payload did not produce visible objects in `20261228T060703011Z-24603-acll51`. A separate pointer diagnostic with all stock objects hidden reached the opposite-corner step but did not advance to height in `20261228T060933938Z-32510-09so4a`. Neither is evidence about the native primitive Boolean result. The editor integration test compares the exact STEP operands through their native loader, direct Fuse, retained result and commit.

The imported native regression is `imported_step_solids_reach_direct_and_sliced_union` in the `cad_editor_import_progress` test executable of `semio-s-artifact-cad-cad-editor`. Its manifest is `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml`. A focused Cargo invocation selects that manifest, package, target and test filter. The independent Boolean browser gate and both fixture oracles have their own production sequence.
