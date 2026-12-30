# R265 standalone IFC editor release

R265 is staged in the Pages checkout. The eight-file inventory totals 6,626,722 bytes with SHA-256 `029fb57da349e9e5efb65e8e9e4bd1f7ff51a8999cf4cff559a98739a355644d`. The user retains commit and push.

Undo and Redo protect pending edits using the existing bounded discard dialog and exact owner, revision, selection, and draft identity. Keep and Escape retain input. Confirm continues the requested history operation. A changed draft invalidates the old confirmation. The keyed prompt applies conservatively when history may refresh a draft; unrelated drafts that already survive the history replay remain intact.

The previous build silently replaced an unapplied integer property draft with its older value (`20261229T224836330Z-73123-dha4mj`). Exact R265 Chromium passed 5 tests with 52 assertions, covering property, Name, document name, replacement, keyboard history, and measurement (`20261229T225609613Z-40835-ebjfde`). The earlier-edition suite verified Keep, confirmation, and exact original/committed bytes in IFC4 English and IFC2X3 German (2 tests with 18 assertions, `20261229T225745792Z-44245-b805f5`).

Strict candidate and ordinary validation passed (`20261229T225543837Z-39967-hjts85`, `20261229T225653167Z-42444-rz5ugp`). Two independent bundles authenticated (`20261229T225553935Z-40362-rgrhxh`). The guarded source plan `d0bda8d6f72d48248ee34c4a2b81a08fced2baffe802c922882b61f67a066600` applied successfully (`20261229T225647206Z-42209-8wq48y`), and the ordinary build matched all authenticated bytes (`20261229T225703161Z-42814-mgyd8c`). Checkout staging and independent comparison passed (`20261229T225750949Z-44499-w5maqk`, `20261229T225755827Z-44699-1bvxcd`).

The full R265 exact regression surfaced four legacy tests around dirty Undo/Redo (`20261229T231340925Z-81483-579w3f`). They expected immediate history with unapplied creation, invalid scalar, or refused Description input. The R274 candidate verifies those dialogs and protects legitimate aggregate drafts up to 128 KiB without widening ordinary navigation.
