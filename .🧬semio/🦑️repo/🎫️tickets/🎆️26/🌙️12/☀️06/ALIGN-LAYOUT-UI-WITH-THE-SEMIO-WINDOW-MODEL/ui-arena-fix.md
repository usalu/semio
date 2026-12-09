# UI arena "no accepting lifetime registration"

Raised by `UiArenaRegistry::borrow`/`borrow_blocking` (framework `ui/contract/values/collection-arena/registration`) when no `UiArenaRegistration` is published in the process-wide registry.

Root cause: test-only. The registry is a process-wide static that is only populated while a `UiArenaFixture` (wrapped by `semio_plugin::artifact_app_laws::FixtureUiArena::admit()`) owns it. `layout_app()` opens one, but 21 panel tests (catalogue, document/artifact, inspection, semantic-contract, page-drawing) build or project UI trees directly without it. Production is unaffected: the plugin reactor `ui-arena` lifetime registers the arena.

Fix: each such test holds `let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();` (nested admits on one thread share the owner, so it composes with `layout_app()`), the same convention as the norm plugin and the framework plugin tests.

Second cause (document tests): built trees dropped without retirement left descendants borrowed at arena close ("UI arena descendants remain borrowed at lifetime closure"); each such test now ends with `projection(tree)` (project and retire).

Forms: three response-browser tests got the same `FixtureUiArena::admit()`; `submission_checks_every_step_and_keeps_visible_answers` now `retire_cold()`s its decoded `PlaybookValues`.

Results: layout panels 21 failed -> 1 failed; forms tests-2 4 failed -> 1 failed.
Remaining, not arena-related (content assertions): layout `every_run_and_structural_operation_has_an_accessible_localized_control` (missing `patchFrame.run.5.start`); forms `submitted_long_answer_retains_a_read_only_paged_view` (`json.contains("readOnly")`).
