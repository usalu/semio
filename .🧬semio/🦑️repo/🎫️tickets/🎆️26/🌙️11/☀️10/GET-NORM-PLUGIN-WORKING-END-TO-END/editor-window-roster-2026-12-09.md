# Norm editor tests: exact window roster (2026-12-09)

## Cause
The framework now requires the target window (`ViewModel.window_id`) to be listed in `ViewModel.window_instances` (`window-config.window-context` / `window-transient.window-context`). Every norm editor test helper `render` built a `ViewModel` with `window_id = LiveRequest::thread_label()` (the headless caller's evaluation owner) and an empty roster, so rendering faulted.

## Fix (once, shared)
- New `semio_s_plugin_norm_app_surface::headless_view(window_kind_id) -> ViewModel` in `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🖐️handcrafted-windows/🦀️.rs` (region Headless): window id = thread label, roster holds that instance with the rendered body key as its window kind. The framework exactness check is untouched; an unknown body key has no owner, so it stays a no-op there.
- All 16 norm editor test helpers (`🧪️tests/🔬️unit` and `🧪️tests/🧰️context` of en1990, en1991, en1992, en1993, en1994, en1995, en1996, en1997, en1998, en1999, din4108, din16798, din18599, iso16757, vdi3805) now call `headless_view(body_key)` (en1993 keeps its `tree_windows`).

## Manifest test
`create_en1990_app` genuinely declares 3 modes (combinations, reliability, fatigue) and 9 window kinds (4 signature + 3 standard + viewport + diagrams), same as EN 1992. The test expectations (1 / 5) were stale; updated to 3 / 9.

## Verification
`repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p semio-s-artifact-norm-en1990-editor` (run `en1990e`): 47/47 integration and 42/42 unit tests pass, including `the_manifest_stitches_every_taxonomy_node` and the 10 former `window-config.window-context` render failures. Earlier runs failed only on a full disk (`No space left on device`) and one custody `WouldBlock`, not on the change.
Not run by me: EN 1992 and the other 14 norm editors (the coordinator's serial sweep covers them); their helpers received the identical one-line substitution.

## Files changed
- `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🖐️handcrafted-windows/🦀️.rs` (new `headless_view`)
- Editor test helpers calling `headless_view(body_key)` under `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/`: en1990, en1991, en1992, en1997, en1995, en1996, en1998, en1999, din4108, din16798, iso16757, vdi3805 in `🔬️unit/🦀️.rs`; en1998, en1997 also in `🧰️context/🦀️.rs`; en1993, en1994, din18599 in `🧰️context/🦀️.rs`.
- en1990 `🔬️unit/🦀️.rs` additionally: manifest expectations 1/5 -> 3/9.
- This report.
