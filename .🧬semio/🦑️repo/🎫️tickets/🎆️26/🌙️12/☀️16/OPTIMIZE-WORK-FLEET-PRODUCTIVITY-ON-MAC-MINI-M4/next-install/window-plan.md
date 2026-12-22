# Next install: the single window (plan for the parent and the sibling)

Opens when: g1-server's replica runs again (macOS consent), the six paused workers are back (return-worker.sh, m06 last with rebaseline), and both sides send "ready".

## Order, sets, file counts, who

| # | Set | Files | Who | Gate before the next step |
|---|---|---|---|---|
| 1 | Sibling round 11: Stage 1 … R1 + serving (30 batches) | 163 | sibling | its drift refusal, strict parse, bun import per batch; rollback copies |
| 2 | Sibling additions: causes2, status-dup, strict-check, mesh-shell (9 batches, incl. boot program 🥾️entry/🟨️.mjs → bootVersionV1 57, mesh gate 39, `shell` removed) | 24 | sibling | same; it sends "landed" with the final shas of 🥾️entry/🟨️.mjs, 🥾️entry/🧬️schema/🔣️.json, 🥾️entry/🧪️tests/🚪️gate.ts |
| 3 | Our Rust set: m06's repo-cli crate split (with its manifests), m13's revise_waiter, item 2 (edit after the apply by content + burst rule with own-re-apply exemption), items 3–5 (hub runs only promoted natives; consent-pending/start-hung without loops, healer limit; seal recheck), item 6 (withdraw verb, pruning keeps newest promoted), item 7 (builds never rewrite lockfiles; only the lock step writes; message names crate/edge; deterministic lock step) | about 110 | me | base check per file against live (entry files against the sibling's landed shas from step 2; my merged versions keep one bootVersionV1 = 57); landed as one set |
| 4 | Lock step: `repo dependencies lock --all` once (sibling's io-base64 line, m06's split, item 8's fixture-reader lines, the 10 wfc workspace line pairs) | lock files | me (lock keeper) | output byte-identical on a second run |
| 5 | Item 1 (adoption of the promoted green generation with the narrow server trust rule, 🔄️native/README.md) on top of the sibling's native inputs | 24 | me | — |
| 6 | Item 8 framework part (SEMIO_FIXTURES_UPDATE, helpers TS/Rust/Python, guard) + the 11+3 reviewed proposals | 100 + 14 | me | fixture guard 0 findings |
| 7 | Clone guard as a repo tool (make-clone check) with a test | small | me | — |

## Reruns on the live tree (me), after step 6, before the cut

- `cargo check --locked -p semio-framework-repo-cli` (includes the repo-cli hook of item 7 and m06's split, which could not compile in the clone)
- Rust: replica engine, daemon, lock, conflicts, tiers, native, sidecars (healer), entry, capacity-ledger (m13), request crate, fixture crate
- JS: replica main, kept-clash, base-guard, replay-history, publish-base, blind-puts, conflict-holds, stale-ring, sync-switch, tiers, entry gate/withdrawal/native/liveness/hydrate, installation, fleet-command, materialization, fixture suite in both modes
- the three clone-only python-environment failures (tiers python oracle, case-only rename, sync-switch oracle) must be green; held-ancestor must run
- oracles: tiers (≥356 vectors), lock 42/13/8, spawn-site inventory = live, fixture guard 0
- known exceptions allowed only as already listed: echo-revert (1), case_e load case alone-green

## Then

Capture with gate 2 (tested files identical, closure changes covered); install; trials on m10 and m16 (normal start writes state well within 90 s, nothing falls into consent-pending or start-hung, no unsealed start); promotion only after both are clean; g1-server adopts only the promoted native; fleet rollout.

## Not in the window (blockers for their authors)

g1-server-1200 estimates oracle, -1201 managers fixture, -1202 precision partial expectations, -1203 wfc generators (proposals), -1204 25 bim/cad/layout migrations (unverified); 1194 lock-sync gate stale locks, 1195 trampoline file abort, 1197 replication test duplicate import, 1198 os-store testkit feature.

## Change of shape (parent, 2026-12-21 ~12:40): rerun first, then one batch

1. Right before the window: a fresh guarded clone of the live tree (`make-clone.sh <dir> …`, then `--verify`: 0 links into the live tree).
2. In that clone, apply all seven sets in order with their base checks (the sibling's 39 batches by the sibling, then ours), run the lock step there, and run the full rerun there (CLI, all touched crates and suites, the Python cases, oracles, fixture guard 0). Fix anything red in the clone.
3. Land all seven sets plus the lock result into the live tree as ONE batch, back to back with no pause between sets (about 420 files), so the fleet never sees a half-landed tree for long. Base check of every file first; if any base changed meanwhile, land nothing, redo that set in the clone, then land the whole batch.
4. Right after landing: live smoke check (`cargo check --locked -p semio-framework-repo-cli`, drift check over all landed paths = clone content), then the capture with gate 2, install, trials m10/m16, promotion, g1-server adopts only the promoted native.
- Sibling agreed (12:4x): 39 batches = 30+9, 212 entries, 187 paths; dry run 0 drift; step 2 landed shas bcc0133fc50c / 481629b89c16 / ba24add25920; landing tool land.py 1 39 --together --manifest=… --repo=<clone> (base checks, rollback copies, import and strict parse per batch), same command without --repo for the live batch. Item 1/6 list (24 paths) has 0 overlap with the sibling's 187. |
- Item 1/6 list corrected: 23 changed files; 🚦️ready/🦀️native-source/🟦️.ts is unchanged (only referenced), not ours; 🥾️entry/🟨️.mjs = merged version on the sibling's bcc0133fc50c. |
- Parent: burst exemption NARROW (own last published only; reason: a one-version-back burst is what checkout/stash/restore does to someone else's fresh change); the burst check must cover plain edits over an applied head too, both engines, with m20 as plain-edit vector and a single plain undo going out. Given to the engine agent. |
- Item 2: lone undo by content after the apply built, but breaks 12 resume/jump protection tests (m04-wave protections); options (a) unrestricted, (b) only while not resumed/jumped since the apply (recommended), (c) revert; decision with the parent. Own-re-apply exemption only reachable via verdict functions (lineage fix on the list). |
- Parent decided (b): content after the apply wins only while the replica ran continuously since the apply; after resume/jump the stamp protections hold (visible conflict, bytes kept); 12 tests keep their expectations, two counterparts added. Own re-apply: check end to end that it is never silently overwritten (fix if so, test both engines); remove the exemption row if own re-applies can never be burst members, else keep with an end-to-end test. Given to the engine agent. |
- Item 2 (b) built: RunContinuityCase; 7 of 12 restored tests pass; JS resume detection gap being fixed (per-run continuity marker like Rust); own re-apply never silently replaced, exemption kept with end-to-end test; 5 old tests contradict the running-replica rule: recommended to rewrite 4 Rust expectations and fix the JS test's setup; decision with the parent. Oracle 377/0. |
- Parent approved: 4 Rust expectations → goes out with head as base, recorded (assert ledger row and replaced head bytes reachable); JS test marks the resume before the scan and stays a hold; renames where needed. Given to the engine agent. |
- Item 8 final: 98 files (journey Cargo.lock files untracked, reverted to live); root and 🧰️framework locks get two fixture-crate lines (semio-framework-hash, serde_json) via the lock step. |
