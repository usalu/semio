# ⚛️ 189: publication is all or nothing

On top of 185–188 (stack B). Not compiled or run; `sh apply-b.sh --check` only.

- `BodyTransfer::absorb`: walk and label count stay stepped and read-only; the last step reserves labels and copies everything. `append` keeps the old slot-by-slot copy for the boolean's private body.
- `BooleanJob`: that step also records the history; `Recording` phase removed. New `BooleanJob::admit`.
- Staged operation: no `unpublished_topology` hold; close writes nothing.
- `boolean_job_sync`: compound operands are no longer united in the session body during admission.
- Kernel adapter: handles of an output that never left the job are disposed on close.
- Laws: cancel at every publication step (`stepped`, engine `⏱️operation-jobs`, flow `📣️retained-notices`), body and live handles compared. Byte identity has no third-party oracle.

## Limits

- The last publication unit grows with the result. In the kernel adapter a unit above the 16 MiB quote with no larger grant fails after the write: handles are released, the entities stay until retention.
- 174's direct-call discard restores the live handle set only: the whole call has already written the session body, and its entities stay until retention. Byte identity there needs an arena rewind, not done.
- Same for a kernel-adapter turn refused after its commit.
