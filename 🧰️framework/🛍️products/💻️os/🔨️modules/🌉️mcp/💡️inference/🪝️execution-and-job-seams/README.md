# Design Notes

## Preserved Source Rationale

<a id="source-notes-67"></a>

### 🦀️.rs:67

#region 🔖️JobSeam
💡️ The `job_` handle payload an expensive inference execution would mint via
`crate::handles::HandleTable::mint(HandleKind::Job, ..)` once a real `artifact-infer` route
exists — `job_get`/`job_cancel` (`🦀️.rs`'s own `DECLARED_STUB_TOOL_NAMES`, still
unimplemented) resolve/`mark_terminal` that SAME shared `HandleTable` by the id `mint` returns.
This facet never mints one itself: no execution route exists to mint FOR yet, and an inert job
handle nobody could ever progress would be its own kind of fabrication. Pinning this shape now
means wiring the two sides together later is additive, not a redesign.
