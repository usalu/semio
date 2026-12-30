# 🍃️ 140: sheet booleans, sheet and compound split

Existed: the boolean engine took solids only; a face or shell operand refused. A compound operand of a boolean was already united (direct path only). Split took one solid. The editor's retained boolean refused everything not certified.

- Cut and intersect with a sheet (face or shell) against a solid or compound trim the sheet (`SheetJob`, the boolean engine in a sheet mode). Parts lying on the solid stay in intersect and leave in cut. Intersect commutes. Nothing left: empty compound and notice `boolean.sheet-trimmed-away`.
- Split takes a sheet (in-plane parts go to the normal's side) or a compound of solids (per member, `MemberSplitJob`). A side left empty: `split.plane-beside-solid`.
- New `BrepOperation::{Fuse, Cut, Intersect}`; sheet and compound operands run them on the direct and the retained path (progress, cancel). Uncertified retained splits now fall back to the kernel too.
- Still refused (`boolean.sheet-operand`): union with a sheet (coplanar ones too: the brep crates do not depend on the 2D booleans, adding that is manifest churn), solid cut by a sheet, two sheets.
- Still refused, not this entry: the retained boolean of two uncertified single solids ("general face imprinting is not funded"; pinned by `general_boolean_acquires_source_faces_before_the_unfunded_imprint_boundary`). The new kernel operations could replace that path.
- `boolean_job_sync` (interactive one-shot API) still takes solids and compounds only.

Tests: `⚙️engine/⏱️operation-jobs/🧪️tests/🍃️sheets` (Rust) and its Manifold oracle (passes under Node with a shim, not under bun); fixture beside them. No retained flow test. Nothing compiled.

Reviewer, please check: compile; `copy_solid`, `ensure_boundary_pcurves` and classification on open wrapped sheets (cylinder wall trims, a face partly coplanar with a solid face, a closed shell used as a sheet); `validate` of the results (not run by the job); that routing by operand `kind` in `〰️analytic-curves` funds the kernel run within its grants; that certified retained split tests (refusals included) still hold now that any refusal falls back to the kernel; the notice text "solid" for a sheet split that misses.
