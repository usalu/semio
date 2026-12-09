# Status and Velocity Report (2026-12-08 08:40)

## Goal progress: window model in the layout editor

The window-model work itself is done. What remains is making every affected test suite green end to end, and most of those suites were broken by unrelated drift.

| Area | State |
|---|---|
| Tools app-wide, Utilities/Actions/Window Options window-specific, Preview selection-free | done, tested, verified in the browser |
| The same rule in equation, BIM, norm app-surface and 15 norm editors | done (`window-selection-audit.md`) |
| Transform, footer panels, inspection/tree, export stepping | done, verified in the browser |
| Selection stroke constant on screen, Blueprint/Preview fit in the safe area | done, verified in the browser (`browser-e2e.md`, sixth pass, 2026-12-07 15:58) |
| Equation editor | green, 59/59 |
| Norm editors | din18599, en1992, en1997, din16798, vdi3805, iso16757 (38), en1990 (39) and en1993 (80/80, remedy law included) are green. en1994 is in its final run. |
| Layout workspace | all 15 drifted packages compile again. About 22 tests still fail, plus one aborting `diff` binary; two agents are on it. |

## Update 08:40
- **Incident: source trees deleted from the shared worktree (08:05–08:19).** About 72,000 tracked files vanished across several plugins (norm 34,795, stdio about 30,000, remodel, cad, note, raster and others). The norm tree is restored from the git index; only missing files were written. Edits made after the index snapshot were lost: the window-owned live session sweep and the `MAX_REMEDY_WRITES` consolidation. The session pool, foreign-baseline flag and cancel handle survived. The sweep agent is re-applying its work. A separate agent is finding the root cause and fixing it in the repo tooling (`source-tree-deletion-incident.md`).
- **Durable-group crate split** by another agent broke the norm and parser builds. Both are fixed by moving `close_controlled_turn` and `close_factory_turn` into the commit crate and adding a `journal_receipt()` accessor.
- **Parser and `detach`:** JSON parsing is about 3.5 times faster (a 1.07 MB oracle went from 1.58 s to 0.45 s). The en1993 history test went from 54 to 34.9 min. Memory-move samples went from 3,450 to 794.
- **Latency gates are enforced only in release, and en1993 fails them:**

  | Gate | p95 | Budget |
  |---|---|---|
  | drag | 63.4 ms | 12 ms |
  | touch-drag | 37.2 ms | 24 ms |

  The other four gates pass. The likely cause is the document-equality scan over pooled sessions on every drag tick; window-owned sessions remove it. Long-term improvement: run the release-tier benches on every change to a norm editor, not only on request.
- **Layout:** the diff, list-delta, scene, flow, validation, content, frames and decisions suites are green (0 failures). The export engine failures are still being worked on.

## Running now
- **Norm agent (Sonnet):** the full en1994 and en1993 runs on the new session pool. Next: thread the request cancel token through `NormFamily::live_report` and the 15 editors (about 60 files), run the latency benches, write the audit entry.
- **Layout diff and mutations agent (Sonnet):** the `diff` laws, including a SIGTRAP abort in proof retirement, plus single failures in scene, flow, validation, content, frames and decisions.
- **Layout export engine agent (Sonnet):** 14 failures (max-size caps, glyph/font checkpoints, retained plans, drawing read, PDF text, laws).
- **Pack JSON parser agent (Sonnet):** a framework performance fix. One en1993 history test takes 54 min, all of it in the stepwise JSON cursor and retained-clone metering.

## Expected finish
- Norm editors including the token sweep: about 07:00.
- Layout remaining failures: about 08:00–09:00. The `diff` abort is a framework defect and may take longer.
- Parser performance: about 07:00.
- Browser check of stroke and fit, final layout suites, cleanup and ticket close: about 10:00.

These estimates assume no new drift from parallel work. Drift has added hours several times so far.

## Problems found and fixed since the last report
- **`repo` CLI broken** ("module targets has no single matching file"): the native graph producer was missing `targets.rs`. It is ported with tests and the CLI works again (`repo-cli-restore.md`).
- **Host-capacity warden kills:** cargo that runs outside `repo capacity run` gets SIGTERM, and granted builds are cancelled at the swap ceiling. Every build now runs through a grant (3000 MB, 2 jobs) and retries on exit 143.
- **The disk pruner corrupted a live build:** at a 2 h age it deleted a `proc-macro2` hash that cargo had just planned against. It now runs only below 3 GiB free and deletes only hashes older than 6 h, and the lesson is in memory.
- **A stale waiter:** a monitor waited forever on a deleted log. I stopped it.
- **Equation editor:** native Pack pair declarations, the binary operation wire and the generation law are fixed; 59/59.
- **Norm product defects (beyond the test fixes):**
  - **Remedies:**
    - en1993 fire, flange-area and bearing remedies pushed checks the wrong way or were offered when they could not work. They are now offered only if they make the check pass.
    - en1994 remedies, in 4 families, are fixed the same way.
  - **Data:**
    - German en1993 diagram titles were English.
    - Bolt tables showed NaN columns.
    - Unordered axis domains are fixed.
    - The en1994 showcase asset was stale.
    - Fire checks lost their subject id.
    - An NDP read leaked between evaluation units.
  - **Evaluation session, now with concurrency laws:**
    - A cancel of the process-global session could truncate another caller's commit or report. Each caller now passes its own `CancelToken`.
    - `report_for` of another document left stale memos that a later commit served. A foreign-baseline flag now triggers a full read-hash sweep only when needed, so a normal keystroke stays O(changed).
    - One global mutex was held across a whole evaluation, so one window's long evaluation blocked another window's render. There is now a session pool (primary plus up to 7 leased siblings), and cancel no longer takes the lock.
- **Layout drift (by the agent before the current two):**
  - **Fixtures:** 124 respelled to the new float format. The TS twins compare parsed values, so they are unaffected.
  - **Field changes:** `spread_id` was added to page patches and `color_profile` removed from the link patch.
  - **Ports:** the export tests now use effect-driven admission and authority-handback close.
  - **Framework fix:** `list-delta` `canonical()` now orders modified rows by key, a real determinism defect.

## Anticipated risks
- **Framework gaps in `diff`:** "no controlled default construction" and "issuer retains an issued action" are framework retained-construction gaps. They may touch shared crates that other agents are editing.
- **Max-size export tests now fault:** this may be an intended product change. If so, the tests get ported, not the product reverted.
- **Memory pressure is the binding limit:** swap is 7.15 of 8 GB used, so the warden cancels builds and they retry. Each retry costs 5–15 min.
- **The shared `rl-b` build dir:** its cargo lock serializes the three agents' builds. It is 75 GB, so a second dir does not fit in the 15 GiB free.

## Resource use (03:05 snapshot)
- **CPU:** load average 15–17 on 10 cores, so saturated.
- **Memory:**
  - Physical memory is full: about 7k free pages of 16 KiB.
  - Swap is 7.15 of 8 GB.
  - The capacity scheduler limits builds to about 3 at a time.
- **Disk:** 15 GiB free, with the pruner standing by.
- **Agents:** 4 Sonnet agents in parallel plus coordination. More agents would not speed things up: they would wait on the same memory grants and the same build-dir lock, and more swap means more warden kills.
- **The fleet is not used:** builds are pinned to `SEMIO_OFFLOAD=never` because offload was not reliable for cargo test. That is the biggest unused resource.

## Clean long-term improvements (highest leverage first)
1. **Fleet offload for cargo test, made reliable and the default.** One Mac serializes about 3 builds under memory pressure, and 50 machines would turn hour-long queues into minutes. This alone would likely have cut this goal by more than half.
2. **One shared, content-addressed Rust artifact cache owned by `repo`, with GC by last use.**
   - It replaces ad-hoc scratch build dirs (`rl-b`, `eq/b`, `pj-b`) and hand-written pruners. One of those pruners corrupted a live build.
   - It also removes the single cargo lock that serializes all agents.
   - Every plugin artifact is its own Cargo workspace, so the same framework crates compile again and again.
3. **Measured memory grants.** Reserve each crate's recorded peak RSS (the ledger exists) instead of a flat 3000–5000 MB. More builds would fit, and the warden would cancel fewer at the swap ceiling.
4. **A compile-drift gate on framework API changes.** Run `cargo check --tests` across every workspace that `repo affected` lists, on each framework change. Most of this goal's extra hours went to fixing test crates that had silently stopped compiling (layout: 15 packages; equation: 61 errors).
5. **A fixture regeneration recipe per crate.** Product format changes, such as the float spelling and new fields, should come with `repo test <project> --update-golden` that rewrites fixtures through the product writer. Today agents write one-off scripts.
6. **`repo test <project>:<suite> [filter]` for every crate, writing a structured JSON result** (counts, failures, panic text). It would replace hand-written `capacity run … sh -c 'env … cargo test …'` lines, `tail | grep` watchers that hang on missing markers, and runs killed before the panic text was printed.
7. **Concurrency and latency laws in the editor framework template.** The norm session defects (global cancel, stale memos after a document swap, a global mutex held across evaluation) surfaced only as flaky parallel tests. Laws generated by the framework would catch them at creation: foreign-cancel isolation, no cross-document starvation, exact incremental results after interleaving.
8. **Split long suites into a separate tier.** Some tests take 54 min (the en1993 history test) or 25 min or more per suite. Profile the slow ones (the parser fix is in flight) and move the rest to a long tier, so the default loop stays fast.
9. **Faster browser descriptor builds.** A Rust UI change needs a 45–80 min rebuild before any browser check. A partial rebuild per component facet would make browser checks routine.
10. **Per-agent generated folders** (`🗑️generated/<agent>/`), so one agent's cleanup can't delete another's running inputs.
