# CAD View Scene Verification

The fresh `cad_editor_view_scene` executable completed 14/15. `a_reference_row_names_its_set_verbs_over_one_target_that_asks_for_the_inverse` panicked while constructing the row because no UI value arena Source was registered. The test directly constructs a tree item, unlike host rendering, and its arena must be admitted before construction. Added `FixtureUiArena::admit()` with the same lifetime and API used by adjacent panel tests; the existing projection retires the row before the arena guard drops. This test-only correction is awaiting a filtered native rebuild through the ticket admission/link-probe, label `view-scene-reference-rerun`; it has not yet been verified. The original 14/15 log is preserved under `link-fixture-suite-view_scene.log`.

The `cad_editor_view_model` build is still active; no fresh test result yet.

Fresh `cad_editor_view_model` completed 17/17 in 13.91 seconds, including pane addressing by open window id, foreign pane rejection, and the live selection/gumball cases. The filtered scene rerun remains queued for admission.

The filtered scene rerun was admitted, but failed to compile before executing the test: `semio-plugin-operation` references `semio_framework::kernel::HostEffectOrigin`, while the kernel defines that type and the framework facade omits it from its explicit reexports in `🧰️framework/📦️packages/🦀️rust/🦀️.rs`. The compile error is unrelated to the test change and has been reported for coordination with the active effect-origin work. The scene fix therefore remains unverified.

Confirmed five plugin consumers use the public `semio_framework::kernel::HostEffectOrigin` route. Added the missing explicit facade reexport and queued the filtered test again with distinct label `view-scene-reference-retry2`. The compile fix and scene test are awaiting the retry.

Retry2 passed the earlier missing `HostEffectOrigin` reference and reached CAD modes, then failed at compile with unresolved `semio_s_artifact_cad_cad_play` imports introduced by the concurrent viewer extraction. That dependency fix is owned by the viewer-extraction agent; no scene test ran. The grant was released. Requeue scene once that source fix lands.

The viewer extraction now resolves `world_scene` through its kit facade. Filtered scene retry3 and the combined view-model selection/pivot suite are queued through ticket admission, awaiting memory capacity. An already queued full history-convergence run is also present; no duplicate was started.

Retry3 compiled through the facade and viewer changes and passed the formerly failing reference-row test (1/1; 16 filtered out). This validates the fixture arena correction. The earlier full suite had 14/15 before that correction; the complete current suite has not been rerun.

The linked retry3 scene binary subsequently passed all 17 tests from the package directory with the configured 64 MiB stack (32.01 seconds). The combined view-model retry compiled past its earlier `serde_json` assertion errors, but its test binary rustc was terminated by SIGTERM amid raised memory pressure; no test ran. This is a resource termination, not a reported Rust type error.
