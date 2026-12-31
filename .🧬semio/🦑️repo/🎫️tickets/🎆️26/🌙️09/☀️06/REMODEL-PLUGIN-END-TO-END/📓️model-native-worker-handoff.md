# Model native worker handoff

The Model regression has **not** run to completion. The local route dry run `20261231T053859561Z-25361-4d5fdr` selected `cargo-test`, package `semio-s-artifact-remodel-remodeling-modes`, and its library. It did not compile or run the test. The previous remote-only attempt timed out without a result; see [release verification](📓️31-release-verification.md). No worker probe or local compilation was repeated here.

The test's Rust name is `editor::remodeling::modes::model::windows::model::component::model_preview_tests::prepared_model_photo_is_source_exact_and_independent_of_camera_visibility`. The library wiring is in `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📦️packages/🦀️rust/🦀️.rs`; the window's `🦀️.rs` mounts `🧪️model-previews.rs` under `model_preview_tests`. `repo test-file` selects the whole library, not that single test.

## Candidate, not an accepted exact result

The current authored fleet catalogue registers `cargo carried` with `--action=test`, `--source`, package, workspace, `--lib` and a filter. The worker receives a content-addressed manifest and verifies files, then invokes locked Cargo through its own ingress in a fresh lane. This is a candidate syntax, **not a demonstrated eligible or isolated run**:

```text
repo fleet run --on=any cargo carried --source=<verified-held-source-folder-or-carried-manifest> --action=test --configuration=prototype --parallelism=1 --packages=semio-s-artifact-remodel-remodeling-modes --lib --filter=editor::remodeling::modes::model::windows::model::component::model_preview_tests::prepared_model_photo_is_source_exact_and_independent_of_camera_visibility --output=<ticket-generated-output> -- '✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling'
```

The filter is a libtest substring, not `--exact`; a successful exit alone permits zero matches. Require the captured `cargo.log` and verify that this exact test ran and passed once. Do not equate a carried-manifest digest with the checkout snapshot digest. The sender excludes caches, dependencies and ticket files, rejects remaining non-regular entries, and requires a source closure matching the intended held cut; no suitable current held projection or transferred manifest was established. A former projection integration is documented in [managed projection](../../../../🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/carried-managed-projection.md), but the current sender call directly uses `sendCarriedSourceV1`; this audit did not establish that integration in the promoted launcher.

More importantly, the current worker environment for carried Cargo sets `SEMIO_OFFLOAD=never` but does not set the compiler input-root bound. The separate [fleet audit](../../../../🎆️26/🌙️12/☀️27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/carried-source-lets-a-macro-read-the-workers-checkout-2026-12-30.md) identifies a macro that can consequently read the worker checkout. Carried tests also lack the remote-action sandbox according to [the fleet sweep](../../../../🎆️26/🌙️12/☀️27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/crate-sweep-what-we-know-2026-12-31.md). Therefore content verification alone does not establish exact-source execution or worker isolation. Existing work on test-result reporting overlaps this runner area: [carried test report](../../../../🎆️26/🌙️12/☀️27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/a-carried-test-tells-its-whole-result-2026-12-31.md).

`repo stage cargo` is a local checked live-plus-stage overlay, invokes the local `repo cargo` ingress, and does not expose worker selection. It is not a checked isolated worker handoff. Do not use it to bypass the local disk floor or assume that its overlay is remotely carried.

Relevant authored sources: `🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/🧬️schema/🔣️.json` and `🟦️.ts`, `📤️send/🟦️.ts`, `🔌️client/🟦️.ts:218-224`, `👷️worker/🟦️.ts:121-136,189-207`, and `🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts:49-55,140-161` under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`. These are source observations, not evidence that the installed or worker implementations have promoted them.

Blocker `g1-m01-230` records the isolation and exact-test-evidence gap. The existing ticket remains open for the parent session.
