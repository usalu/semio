# Saved document navigation acceptance

The full production and large Checks verifiers previously required a page load for New and Open. The current ShellHost dispatches New through `createNewDocumentV1` and keeps the new app document in the same page. Its local catalogue Open also runs `openKeptFile` in-page. The inline browser document owner can still reload for its own open path. Neither event is a universal transition contract.

The shared verifier now observes the active local document ID through the owning catalogue dialog or inline list, requires a different ID after New and the exact original ID after Open, and retains the existing document content and Checks result assertions. Explicit browser reload checks continue to require the verified bootstrap. The source also shows that the new document is immediately kept, so its transient `fresh` state is not a reliable completion signal.

The JSON fixture exercises both owner shapes with the independent jsdom DOM implementation, including identity changes, reopening and refusal to accept a missing identity change. Bun focused run and syntax diagnostics are recorded in the handoff; real browser execution remains pending the published cohort.
