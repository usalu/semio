# Norm viewer handcrafted tests: UI arena registration (2026-12-09)

## Finding
`handcrafted_tests::the_viewer_windows_speak_both_languages_and_never_carry_a_command` (EN 1990, EN 1991 equivalents) panicked at `collection-arena/🦀️.rs` `with_ui_value_arena`: "UI value arena requires its actual registered Source ... UnsupportedOwner". The framework now requires the process-wide UI value arena to be registered by its real Source while a tree is built. The host does this; tests that call the viewer render path directly did not.

## Fix
The established fixture is `semio_plugin::artifact_app_laws::FixtureUiArena::admit()` (re-export of `semio_plugin_testing_caller::FixtureUiArena`, wrapping `UiArenaFixture`): it serializes tests over the process-wide registry, opens the real Source, nests on the same thread, and returns it on drop. The framework check is untouched.

Every norm viewer handcrafted test that renders now holds `let _arena = ...FixtureUiArena::admit();` as the first statement of its render helper (`render` in EN 1990/1991, `shown` in DIN 18599, DIN 16798, DIN 4108, EN 1995/1996/1997/1998/1999) or of the rendering test bodies (VDI 3805, ISO 16757). EN 1992/1993/1994 viewer handcrafted tests never render and need nothing.

## Files changed
`✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🖐️handcrafted/🦀️.rs` for en1990, en1991, din18599, din16798, din4108, en1995, en1996, en1997, en1998, en1999, vdi3805, iso16757.

## Additional fixes found while verifying
- EN 1990 and EN 1991 `render` helpers compared a `Debug` dump of the `BuiltNode`, which no longer contains window text. They now project through `artifact_app_laws::project_and_retire_fixture_tree(built_to_component_tree(node))`, as VDI 3805 does, which also retires the tree under the held arena.
- EN 1990 fatigue assertion expected lowercase "spectrum"/"Kollektiv"; the window says "Spectrum bins ... Kollektivklassen". The test now asserts those.

## Verification
- `semio-s-artifact-norm-en1990-viewer`: 14 passed, 0 failed (arena registration panic gone).
- EN 1991 and the other norms: not run by this agent. The coordinator stopped the EN 1991 build to protect build-image space; the first EN 1991 attempt had also hit a transient missing-file error in `semio-framework-kernel-identity` (a concurrent cache collection). The serial full sweep must cover them. EN 1992/1993/1994 handcrafted viewer tests never render and were not changed.
- Two builds hit "No space on device" earlier; `repo cargo` collected and retried.

## Files changed (all `.../📕️norm/🗿️artifacts/<norm>/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🖐️handcrafted/🦀️.rs`)
en1990, en1991, din18599, din16798, din4108, en1995, en1996, en1997, en1998, en1999, vdi3805, iso16757.
