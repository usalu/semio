# Sourcing menu interaction audit — 28 December

## 1. Fresh history fails at the shell boundary

At the sampled live state, the shared DocumentLibrary `🧭️session/🟦️.ts:72` requires `current()` and `discard(key)` and invokes `current()` before export. Its Sourcing-reachable menu caller `🪝️shell/🟦️.tsx:586–613` supplies neither. Selecting Fresh history therefore raises a TypeError at the first guard and reaches the localized failure notice without making the requested fresh copy. This is a direct source-level runtime consequence, not a mounted browser observation. The shell's `📤️document-transfer-tabs/🔶️scope/🟦️.tsx` already supplies a revision capture callback; the host and caller must bind the same owner/revision, provide provisional copy cleanup, and invoke the helper with both required ports. The root agent is repairing this caller.

The helper fixture `🧪️tests/🧩️component/🌱️fresh-history/🟦️.tsx` covers successful copy, export failure, source retirement before copy/open, discard after retirement and edit during export. It does not mount the shell caller and thus does not catch omitted required ports. Add a shell-level menu/host test proving a real capture reaches the helper, edit or retirement refuses, the provisional record is removed, and the localized failure is surfaced; include both locales in the later release browser gate.

The Pool/Curated row More menu is currently authored with guarded curate/add, decrement and remove actions in `✏️editor/🧱️editor-vocabulary/🦀️.rs`; its existing clipboard unit fixture checks offered actions and menu placement. This read-only scan found no second comparably established user-facing gap and does not infer a failure merely from pending native or browser acceptance. No test, graph, browser or compiler was run.
