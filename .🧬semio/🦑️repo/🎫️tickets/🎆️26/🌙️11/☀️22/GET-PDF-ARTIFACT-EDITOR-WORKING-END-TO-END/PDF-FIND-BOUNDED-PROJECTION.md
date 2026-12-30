# Bounded Find projection candidate

`pdf-find-lifetime-candidate.test.ts` executes a language-neutral identity decision model against SQLite. Ten cases / 20 assertions passed, covering A→B→A, case and visibility flags individually and together, same window ID after remount, replaced app instance, replaced document mount, different document and equal 64-bit revision prefixes. This tests a proposed acceptance law, not actual host lifecycle or Rust behavior. The native Rust candidate remains unrun: capacity showed negative 1844 MB spare and three waiters, so it was not queued against Rel28.

## Proposed read contract

The owner-anchored data flow in PDF-FIND-OWNER-SEAM-CANDIDATE.md needs a synchronous, nonallocating view operation, not `with_inference_session_cold`, which can create and mutate a session. A candidate framework API is:

```rust
pub enum InferenceRead<R> {
    Ready(R),
    Absent,
    Busy,
    Closed,
    SourceChanged,
}

pub fn inspect_inference_session<T, R>(
    &self,
    name: &'static str,
    read: impl FnOnce(&T) -> R,
) -> InferenceRead<R>
where
    T: RetireOwned,
{
    // Candidate: try-lock; never create, mutate or wait.
}
```

This is an interface sketch: existing owner APIs do not expose this exact read. Require exact typed downcast and fail closed for absent, closed, wrong type or busy; never substitute a global cache. Return only values computed while the owner is borrowed, not references escaping the callback. A closed owner cannot be revived by a render. This method needs framework owner and retirement review, an explicit bounded lookup budget if registry size is not already bounded, and real tests before implementation.

A PDF projection should take an explicitly borrowed source (`owner`, `parent_document_id`, full `[u8; 32]` canonical revision, live mount token, current Find epoch and view scope) from the render-bound `ArtifactView`. Compare it against the stored session before exposing results. Matching must include the same live instance/mount and window lifetime when Find is window-scoped; the current framework does not yet prove that every required lifetime token is available or nonreused. Exact revision includes both full bytes and source identity, not the first eight bytes.

```rust
pub struct FindProgress {
    pub scanned_pages: usize,
    pub total_pages: usize,
    pub known_hits: usize,
    pub active: Option<usize>,
    pub complete: bool,
}

pub enum FindProjection<T> {
    Ready { progress: FindProgress, visible_hits: T },
    Pending,
    Unavailable,
}
```

The render callback should only read a previously published progress snapshot and a bounded range of already placed, visible-page hits. The result count and copied bytes must be explicitly capped by the render grant; an oversized range returns a resumable cursor or bounded prefix with a continuation indicator. No page placement, search advancement, `results` cold fallback, unbounded hit clone, or full cache rebuild may occur inside render. A stale or busy session yields Pending/Unavailable and schedules no synchronous scan. Localized UI can show in-progress status without claiming no matches.

Editor `render_page_body_peers`, `render_view_body`, and reader `render_reader_body` should consume the same projection contract. The 1.4 lift retains the original owner/source scope. Navigation and replacement must not use a different cache or silently invoke `results_through(... usize::MAX)`; their work should request a bounded continuation and preserve ordered user gestures for the same epoch. The producer uses the existing stepped `with_inference_session` with `ArtifactInferenceSessionAccess`, controlled retirement and actual `StepContext`; a stale source is rejected before scan and publication. On replacement or close the owner pays retirement and invalidates outstanding callbacks.

The host completion still needs to project the exact live window and carry original mount identity; captured input alone does not establish that. Tests must cover host binder identity for editor and reader, bounded render costs, empty/busy/closed session, stale full revision and lifecycle replacement, explicit cancellation and retirement, and an independent search oracle. The user-facing action and continuation should only be mounted once these constraints are proved together.
