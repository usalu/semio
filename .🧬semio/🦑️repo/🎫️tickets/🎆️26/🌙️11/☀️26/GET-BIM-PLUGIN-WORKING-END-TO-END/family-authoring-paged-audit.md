# Family Authoring Paged Lookup Audit

In ticket candidate ifc-family-authoring-owner.rs, collect calls PagedList::last before charging its indexed source lookup. In the companion object view, FamilyOrdinalView::get calls PagedList::get from JSON node and object-key callbacks, with no StepContext. The actual list implements get_source_work_demand and get_source_step to meter its depth-dependent traversal. Repeated raw lookups therefore do not establish paid bounded source work for arbitrary selected family size. A source-bound preflight/reborrow boundary or an encoder source API that quotes and settles each indexed read is needed, with cancellation and denial preserving the selected frontier. A constant work estimate is not a general substitute.

PagedList::last does exist. SourceJsonEncoder transfers its output only after its cursor completes, so its use here did not expose a partial output in this review. This is source-only; no compilation or runtime test was performed.


The JSON borrowed cursor has public hidden path and frame fields, but SourceJsonEncoder retains that cursor privately and exposes no pending lookup or demand hook. Its step can invoke source node/key callbacks in both preflight and execution. Any precharge must cover each actual callback, including no-progress and error paths. PagedList::get_source_work_demand(index) is 4 plus tree height plus the count of base-16 page-index digits; the last occupied index bounds that demand across the list. A turn-wide bound additionally needs a proven callback count and all other source traversal costs. A cleaner reusable seam exposes and settles pending source lookups in the encoder before each read. For collect, charge the last-index demand and use get_source_step; the empty list needs no lookup. The candidate reserve_one_funded and push_reserved_effect result shapes match the inspected owner patterns; this is not a compilation.


## Exact 4251e9 recheck

The later family owner now uses PagedList get_source_work_demand and get_source_step for the selected index. The scoped read found no new definite Rust signature/type failure in that change or the bed multi-cuboid weld; whole encoder callback accounting, actual 64-work progress and compilation remain unverified. The inherited opening direction prepayment concern remains documented in mounted-opening-fuel-cap.md. At 01:13:24 UTC Data had 5,366,888 KiB free and swap used was 29,496.81 MiB. No owner-attested disposable reclaim candidate was established. No build or cleanup ran.
