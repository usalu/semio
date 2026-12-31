# Store worker production contracts

Imported the authoritative ArtifactState type at the worker entrypoint. Mutation preparation now derives its lease type from the barrier's pause method, and the pause exposes current ownership: a released, replaced, closed, or invalidated lease cannot authorize readiness. Constructor parameters are explicit fields for erasable TypeScript. Socket command frames are copied to an owned ArrayBuffer-backed Uint8Array before sending.

Focused TypeScript checked the four production sources with zero errors. Native Bun passed all 17 mutation-barrier and preparation tests, including independent SQLite drain accounting, lease replacement, invalidation and cancellation. The barrier capacity test now expects the existing action-busy refusal. The payload byte-copy change was typechecked; no separate payload socket integration test was run. Other worker preview diagnostics were outside this slice.
