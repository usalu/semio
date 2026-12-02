# XLSX Editor Retained Routing

The bounded native editor macro accepts a `work` factory, and the shared `bounded_native_edit_work` remains the correct fallback for other actions. The base, strict, and transitional XLSX editors currently use the default reducer.

`WorksheetAddressCursor` exposes bounded advancement, storage quotes and effects, and incremental storage retirement. The snapshot-bound `finish_authority` can hand the verified address to `ArrayCreationPreview::from_worksheet`; the preview also exposes incremental vacancy storage admission and retirement.

The preview's final step still invokes `finish_array_formula_plan` and `protocol::apply_diff_cold`, and the existing editor subsequently invokes `xlsx_append_recalculated_caches`. These perform artifact-sized allocation and work synchronously. A fully retained route therefore needs resumable admitted construction, recalculation, and retirement of the snapshot and operation owners before it can truthfully satisfy the job's physical accounting. Routing only the lookup and then calling this final reducer leaves the expensive part unbounded.

The repository-managed Python tool was blocked by machine capacity while investigating; no editor files were changed.

### Separate resumable array creation route

The shared `BoundedNativeEditToolJobFactory` advertises one CPU unit per worker step. The current worksheet identity and vacancy cursors already require two, and revision-tree navigation can quote a larger amount based on path depth. Merely overriding `native_edit_work` would leave the route unable to fund those turns.

`stage-xlsx-array-factory-routing.py` stages exclusive `create-array-formula` registration using the existing native factory slot on Base, Strict and Transitional. Scalar and existing-array edits keep their current shared factory. The three staged files passed Rust syntax parsing with their real registration anchors. The proposed factory and its work contract still need workspace integration, tests, and an exact proof of admission for supported worksheet depth. Store preparation must also dispatch the recognized array mutation to bounded forward and inverse preparation before publication. No product files were changed.
