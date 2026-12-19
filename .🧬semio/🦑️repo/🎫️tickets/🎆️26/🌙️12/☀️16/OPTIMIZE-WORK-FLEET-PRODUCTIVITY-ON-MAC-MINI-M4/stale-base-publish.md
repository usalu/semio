# Stale-base publish: a put on a superseded base became the head (2026-12-18)

## Evidence: the `🛤️lanes/🦀️.rs` journal (all origins, hlc order, `base` as published)
| hlc (CET) | origin | content | base | marker | note |
|---|---|---|---|---|---|
| 12-16 23:41 | g1-m02 | 02e5738e (109 206 B, = git HEAD) | 4d60ca3a | | head was 90b13bfb: concurrent edit, admitted |
| 12-16 23:41..23:42 | m20, m07, m15, m17 | 90b13bfb | 02e5738e | reassert | holders of the displaced head re-assert it |
| 12-16 23:42 | m12, server | 02e5738e | 90b13bfb | reassert | the other group answers: the old reassert war |
| 12-17 09:25:56 | **g1-m03** | **5343fbf5** (107 961 B, new content, no `lane_removal_unencumbered`) | **90b13bfb** | none | **head was 02e5738e, published 9 h 43 min earlier** |
| 09:26:21 / 09:26:31 | server, m14 | 02e5738e | 5343fbf5 | reassert | refused as echo by every receiver that has the rule |
| 09:45:04 | g1-m15 | 5343fbf5 | 02e5738e | reassert (60-path set) | m15 re-asserts what it applied |

## Root cause
1. The put that broke the head is **g1-m03 09:25:56**. m03 had not applied the head for 9.7 h (its register still held 90b13bfb), an edit was written on that old file, and it was published with `base = 90b13bfb`, a content the head had replaced. Its content (5343fbf5) was new, so it was neither the "older content" nor a reassert that the existing guards look at.
2. The guards that exist judge the **content**, not the writer's base: `lineage::stale` (journal), `ring_holds` (tiers, Rust and TS `ringVerdictV1`) and `unproven_revert_is_stale` (publisher) all require the put's content to be an older content of the path. A put of new content on a superseded base passes all of them. `admit_chain` (the CAS spec in `⚖️clash`) does say `stale-base`, but it is a spec only: no engine code calls it (`admit_chain`/`admitV1` are used by tests only).
3. Replay of the current engine rule (`lineage::admit` plus `hold_stale_puts`, Python model, same events): m03's put is **admitted**, and then the correct re-assertions by server and m14 are refused as `echo` (reassert over a different head, correct per the echo rule), so the broken content is protected from repair. m15's later reassert (base = head, content = the head it applied) was admitted by the older binaries (g1-m14/m15/m17 ran the 12-16 22:31 binary without `publishCode`; the echo rule is newer), which made the break fleet-wide (followers took 5343fbf5, `rebaseline` restored it).
4. The m15 put on its own is a pure echo (base = head) and is not caught by "base is not the head"; this is why the literal criterion of the task (base != previous head and content = older head) misses it: only 3 events of the whole sequence match it, and the decisive one (m03) matches none of the "older content" tests. The guard has to look at the **writer's base being superseded**.

## Fix (schema first, Rust and TS twins, independent oracle)
Rule `StaleWriter` (tiers): a put whose `base` is an older content of the path's ring (a content the head replaced), is not the head, and whose content differs from the head, is held (receiver) or never published (publisher) when the head is at least `graceSeconds` (900) older than the put (hlc against hlc). Within the grace the write may be concurrent (its writer cannot have seen the head) and still publishes (last hlc wins as before); a put on the head as base, on a base outside the ring, without base, or with the head's content is untouched; deliberate reverts (base = head, or the `revert_covers` gate) are untouched.
- Receiver: `hold_stale_puts` (Rust engine) and `holdStalePuts` (TS replica) hold it, row in `.cache/f/held-stale.jsonl` with `reason: "stale-writer"` (the coordinator's `publish-held` release sweep only reads `publish-held` rows, so it never releases these), finding `stale-put-held`.
- Publisher: the Rust publish walk and the TS publish turn keep the local bytes under `lost/`, set the register to the head and restore it (same path as `stale-base-write`), so a lagging worker never re-publishes and the edit is not lost (reconciled by hand from `lost/`).
- Texts EN/DE: `fault.stale-put-held` (engine and journal faults texts) and `event.stale-put-held` (replica texts) now name both shapes.

## Files
- Schema: `🎣️tiers/🧬️schema/🔣️.json` (`StaleWriterPolicy`, `StaleWriterCase`, root `staleWriters`).
- Rust: `🎣️tiers/🦀️.rs` (`stale_writer_grace_seconds`, `stale_writer_holds`), `🔁️replica/⚙️engine/🦀️.rs` (`hold_stale_puts`, `note_held(.., why)`, `hlc_age_seconds`, publish branch).
- TS: `🎣️tiers/🟦️.ts` (`STALE_WRITER_POLICY_V1`, `staleWriterVerdictV1`), `🔁️replica/🟦️.ts` (`holdStalePuts`, publish turn).
- Texts: `🔁️replica/⚙️engine/🚧️faults/📖️texts/🔣️.json`, `📒️journal/🚧️faults/📖️texts/🔣️.json`, `🔁️replica/📖️texts/🔣️.json`.
- Tests: `🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json` (`staleWriters`, 14 vectors incl. the lanes sequence with its real 35 015 s head age), `🎣️tiers/🧪️tests/🦀️.rs`, `🟦️.ts`, `🐍️.py` (independent oracle); engine scenario `a_put_on_a_base_the_head_replaced_is_held_after_the_grace_of_a_concurrent_edit_whatever_its_content_and_applies_within_it` (`⚙️engine/🧪️tests/🦀️.rs`); TS replica test in `🔁️replica/🧪️tests/🧓️stale-ring.ts`.
- Scripts: `stale-base-scan.py` (read-only estimate, this folder).
(all paths under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`)

## Test results (targeted, native cargo `fleet-opt-check`, load 110+)
- `semio-framework-replica-tiers rings_and_jumps`: ok (ring vectors plus 14 stale-writer vectors).
- bun `🎣️tiers/🧪️tests/🟦️.ts -t "stale writer"`: 18 pass. Python oracle `🎣️tiers/🧪️tests/🐍️.py`: 224 vectors, 0 mismatches.
- Engine `--test scenarios` filtered `stale held echo revert publish`: 59 ok including the new scenario and `an_older_content_on_an_older_known_base_...`; 1 failure `a_lifted_retirement_resyncs_receive_only_before_the_first_publish_and_runs_once`, listed as failing before this change in `receive-only-drain.md` (not bisected: no tree-modifying git).
- bun `🔁️replica/🧪️tests/🧓️stale-ring.ts`: 12 pass incl. the new lanes replay; 1 fail `a_same-batch reassert restores a deleted path` (ENOENT after a reassert over a delete): untouched by the new rule (the delete branch runs before it), not bisected, probably the concurrent edits of other agents.
- Not covered: a Rust scenario of the publisher branch (needs a lagging replica fixture); the TS publisher branch is exercised only by the existing publish tests.

## Estimate of current heads that are stale regressions (read-only, `stale-base-scan.py`, 60 486 non-git paths, 762 MB of segments)
Judged on the newest event of each path (head) against the head before it and the set of contents the path held before:
| class | current heads |
|---|---|
| strict: base is not the previous head and content equals an older head | **52** |
| new content on a superseded base, no marker (the m03 shape; includes post-12-17 events, 118) | **118** |
| reassert returning to an older content over an authored head (`reassert` put whose content is not the newest non-reassert content) | **691** |
| reassert returning to an older content that is the newest authored content (benign: restores the real head, the answer to the first two groups) | 2 804 |
| revert on the head (base = head, older content, no marker; deliberate or unproven) | 849 (ambiguous, not counted) |
| reassert of content never seen as a head | 101 |
The earlier heuristic of 3 513 is dominated by the benign 2 804 reasserts. A realistic number of regressed heads is **about 860** (52 + 118 + 691, overlaps possible) of which the newest cluster is g1-m16 12-17 18:47/18:48 (strict and reassert group, e.g. `🥾️entry/🟨️.d.mts`, `🩺️doctor/🧮️analysis/🦀️.rs`, `🔌️plugin/🖥️host/🔁️poll/🧪️tests/🦀️.rs`) and g1-m14/g1-server 12-18 05:27..07:50 (m03 shape, e.g. `🔲️pixels/🎞️codecs/📦️packages/🦀️rust/🦀️.rs`, `📡️spr/🧵️channel/📸️projection.rs`, `🤝️shared-worktree/🔁️replica/🏃️daemon/🧬️schema/🔣️.json`). Nothing was rewritten. The `restore-reasserted` healer already handles reasserts; the 52 strict and the 118 m03-shape heads are the ones no healer looks at.

## Caveats
- Machines pick up the rule when their daemons restart on the new code digest; the g1-m14/m15/m17 binary (no `publishCode`) is held by the floor gate anyway.
- The grace of 900 s is a policy const; a write on a replaced base within 15 min of the head still publishes (genuine concurrency) and can lose a hand edit (last hlc wins, as before).
- `⚙️engine/🧬️lineage/🦀️.rs` (engine copy of the journal lineage) is a dead duplicate of `📒️journal/🧬️lineage/🦀️.rs` (the engine re-exports the journal module); left alone.
