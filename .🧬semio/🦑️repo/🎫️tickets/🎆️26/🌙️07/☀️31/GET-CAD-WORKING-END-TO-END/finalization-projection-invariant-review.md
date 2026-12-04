# Finalization Projection Invariant Review

Source review of the finalization projection path associated with component `2216a489`; no build or runtime reproduction was performed. Shared-worktree source can change independently of the component digest.

## Concrete retry edge

`replace_committed_member` converts every `OwnershipLimit` from `snapshot_read_erased_now` into `Ok(None)`, so the finalization driver retries with its accepted outcome retained. This is correct for transient `Busy` and temporarily unavailable slots. The lease registry also returns `OwnershipLimit` when its issuer generation is exhausted and when its slot pages have been released. Those conditions are not shown to recover by retry; in that state the already-successful finalization remains pending rather than producing a terminal typed refusal. Distinguish retryable contention from permanent issuer refusal at the typed boundary. This finding is a source-derived liveness edge, not an observed browser or native failure.

## Checked boundaries

The projection resolves the saved exact member key and checks artifact ID, dialect, `generation_after`, and revision against the committed member before obtaining its snapshot. A changed target refuses rather than publishing a mismatched snapshot. The root swap, retirement insertion and `finalized_projection = true` occur together without an intervening yield; later turns skip a duplicate swap. Insufficient grant, a full retirement insertion slot, or transient snapshot admission leaves the flag false and retries with the old root retained. The successful old native child-history overwrite/alternative law covers a normal projection and reload on its linked earlier source, not forced Busy, permanent issuer refusal, retry interleavings, or cancellation at each boundary. No concrete duplicate-attach or stale-target defect was established by this review. Cancellation behavior at each funded boundary is not established by that native receipt.
