# Retrying cancelled viewport textures

Cancelling texture loading closed the current appearance and showed a cancellation message, but left the same closed visual resident with no way to retry. The mounted real visual owner and status component reproduced the missing action.

The surface status now offers Retry (Erneut versuchen) for cancelled appearances. The same owner queues the exact cancelled visual, rebuilds its appearance using the existing geometry lease and image store, and refuses stale map requests. A pending grouped component-gesture barrier defers this rebuild; if the barrier replaces the original visual, exact identity reconciliation discards its old retry rather than rebuilding the newer candidate. The existing pending decoder is reused while shared, and a retired decode that finishes late is closed and cannot replace a new result.

The cancel action stays focused as its label changes to Retry and back. When the status retires, focus returns to a still-connected previous target in the same shell only if the status still owns focus. A moved focus is not taken back.

The language-neutral fixture and mounted React/jsdom tests cover shared decoding across two owners, geometry retention, stale owner requests, English and German actions, focus and late decode retirement. A focused identity test uses the real component visual barrier and verifies an old retry is discarded after candidate replacement; it is not a mounted gesture test. Ticket retry-texture.vitest.ts: 4 passed. Adjacent material and extension-texture Bun suites: 10 passed, 51 assertions. No release browser or native build was run.
