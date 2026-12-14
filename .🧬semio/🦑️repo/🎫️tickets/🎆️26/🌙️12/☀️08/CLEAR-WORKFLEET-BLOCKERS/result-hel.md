# Lane HEL result (12/12 05:42-): heal restart of a stale worker, receiver historic-revert guard

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`.

## (A) Heal never restarts a stale tree as a publisher
- Decision: `🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs` `healDirectPlanV1` now sets `mode` per step with the new pure `healDirectModeV1(ageMs)`: `rebaseline` when the out-of-progress age (max of attestation and hlc age) is unknown or at least `Policy.actions.direct-restart.rebaselineAfterMilliseconds` (staleness horizon, 86400000 = 1 day, schema `🧬️schema/🔣️.json`), else `restart`. New bilingual notice `heal.direct-rebaseline`. `healDirectV1(..., mode)` writes `mode` into `supervisor-restart.json` (only for `rebaseline`). Heal is TS only (no Rust twin of the direct plan exists).
- Order: `🔁️replica/🛟️supervisor` `DirectiveV1`/`SupervisorDirective` gained optional `mode` (`restart|rebaseline`), closed-shape check in TS and Rust (`directive_verdict`), 3 new fixture rows. On a `rebaseline` order the boot stage writes the marker `.cache/f/boot/rebaseline.json` BEFORE it records the sequence as handled and stops the daemon (a failed marker write leaves the order unhandled, never a plain restart).
- Receive-only mode: `🎣️tiers` `rebaselineVerdictV1` / `rebaseline_verdict` (schema `RebaselinePolicy`, `RebaselineCase`, 9 vectors, Python oracle too). Replica TS `publishRoundV1` and Rust `publish_paths`: while the marker exists nothing is published until every origin is read up to its head and the apply queue is empty (`hold`). Then each local file that differs from the mesh head (put head: different content; delete head: resurrection) is kept under `.cache/f/lost/<head hlc>/` and the head is applied over it (TS via `staleBaseActOn`, Rust like the stale-base branch); local deletes of paths with a put head are undone (state forgotten, head re-applied), never published; a path the mesh never saw publishes after the catch-up. The marker is removed by the first full pass that ends with nothing retried and nothing queued (`rebaselineLiftV1`, Rust `publish_all`).
- Reused: snapshot-jump/lost/stale-base-write machinery and the `fence` style catch-up; probation was not reusable (it keys on a retirement record, not on a local tree).

## (B) Receiver historic-revert guard
- Already present (RVT/SW2, not installed yet): TS `holdStalePuts` + `ringVerdictV1` (ring depth 12 + history depth 6) hold a put of an older content on the current head when the writer never saw the head (`sawHeadV1`), `reassert` lifts it, audit in `.cache/f/held-stale.jsonl`; delete heads via `deletedPutVerdictV1`; Rust `hold_stale_puts`/`lineage`. Existing test `🧓️stale-ring.ts` "a blind re-put of a replaced content on a head its origin never held is held" is exactly the m13 shape (base = head, older content). So the m13 puts of "older historic content" (1261) are held by the code in the tree; they were applied only because receivers run the old binary. No new receiver rule was added.
- Known bounded gaps (not closed): contents older than ring+history depth and "never seen content over a newer head" (208 of the 1843, git-HEAD style) cannot be told from an edit on the receiver; they are covered by (A) at the source, not by a receiver rule.

## Verified-by
- TS: `🔁️replica/🧪️tests/🧭️rebaseline.ts` 2/2 (hold while lagging, then differing file kept under lost/, head restored, missing file back, only the new path published, marker lifted); healer tests 15/15 (2 new); `🎣️tiers/🧪️tests` 242 pass, 1 fail = `the checked-in project settings register the hook command...` (project settings registry, not touched here).
- Rust: engine test `a_receive_only_restart_holds_until_caught_up_...` see the coordination line for the run state.

## Not done
- Supervisor test file result and Rust runs: see coordination line. Python oracle for the healer reads the same Policy const only; the direct plan has no Python oracle.
- The two-origin DSL scenario file cannot write the marker, so the end-to-end rule is covered by the TS and Rust tests plus shared vectors.

INSTALL REQUEST (HEL): TS replica daemon + boot stage (`🔁️replica/🟦️.ts`, `🛟️supervisor/🟦️.ts`, `🧷️sidecars/🚑️healer/🟨️.mjs`, `🎣️tiers/🟦️.ts`) and the native replica engine (`⚙️engine/🦀️.rs`, `🎣️tiers/🦀️.rs`, `🛟️supervisor/🦀️.rs`); the healer must run the new code before any other worker is un-retired, and workers must receive the new replica before a `rebaseline` order reaches them (an old replica ignores the marker).

## Status at 06:35
- Supervisor TS test: first run INCOMPLETE (capacity queue 901 s), a retry was still queued; NOT verified.
- Rust engine test and the Rust tiers/supervisor vectors: queued behind the shared cargo lock, NOT run, NOT compiled. Re-run: `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-replica-engine --lib receive_only`, `-p semio-framework-replica-tiers --lib`, and the supervisor crate's tests.

Update 06:40: supervisor TS test 6/6 pass. Rust runs still not executed.

## Final status (all runs real)
- Rust engine: `repo cargo ... test -p semio-framework-replica-engine --test scenarios receive_only` ok, 1 passed (after fixing the E0502 borrow in `rebaseline_caught_up` and a test-count assertion in my own test).
- Rust tiers: `-p semio-framework-replica-tiers` ok, 23 passed (rebaseline vectors included).
- Rust supervisor: `-p semio-framework-replica-supervisor` ok, 7 passed (3 new `mode` directive rows included).
- TS: rebaseline 2/2, healer 15/15, supervisor 6/6, tiers 242 pass + 1 unrelated settings-hook failure.
