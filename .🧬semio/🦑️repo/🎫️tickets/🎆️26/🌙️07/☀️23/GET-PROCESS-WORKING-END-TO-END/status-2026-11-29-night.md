# Status 2026-11-29 23:15 (Process Plugin End to End)

Follow-up to `status-2026-11-29-noon.md`.

## Progress since noon
- **Kernel booleans: differential matrix 118/258 failing → 0 failing (258/258)**, no timeouts (676 s → ~20-35 s), all brep crates green. An independent audit (`kernel-test-audit.md`) found several loosened checks; an agent is re-tightening them and fixing the causes (`kernel-tests-retightened.md` pending).
- **JSON/TXT import implemented** (one format table drives picker, declared kinds and dispatch; localized refusals). Undo after placement was a scenario error: Undo is correctly offered, in the History panel by design.
- **Export after history edits** (`OwnershipLimit`) and the **second oversized-file path**: agent working.
- **Machine capabilities**: native laws for every capability of every extension machine; agent working (Stud Welder, Waterjet, Laser suspected defects).
- **Accessibility**: pane toggles expose `aria-expanded`/`aria-controls` and keep focus; Command groups are a labelled tablist (en/de); tree rows have short accessible names with `aria-describedby`; row toggles `aria-pressed`.
- **Viewer** opens documents with history (cold replay catalog).
- **Browser harness** rewritten for the shell rework (Actions panel moved to the navbar/footer).
- Infrastructure: dev server 6022 supervised and run under a capacity grant (the memory guard cancels ungranted heavy processes); hub build retries on guard kills and transient shared-tree compile errors; browser runs capacity-gated.

## Current acceptance (k2300, hub 21:58)
- Pass: panels 13/13, transfer 23/23, load-trace/role-cycle earlier.
- Steps, history: only a new console error `interaction selection lost reason=store-readback-lost` → to investigate.
- Place: PL4 "no free canvas point" (scenario pointer/geometry), viewer V4/V5 (Open-with/Export action location).
- docs: BiDi port owned by a leftover Firefox (runner reaping covers only its own port).
- Remaining runners (history-edit, world, machines) in progress.

## Expected finish
Remaining product fixes (selection readback error, export ownership, machine capabilities, kernel re-tightening) → one more hub rebuild (~1 h) + acceptance (~2 h) + native acceptance (process crates, descriptors, TS) (~2-3 h on this machine). Realistically **~6-8 h**, dominated by build/queue latency.

## Problems faced since noon
1. Shared-tree concurrency: another ticket's shell rework broke every browser scenario twice (harness rewritten); transient compile errors from other agents' in-flight edits.
2. Memory guard now cancels any ungranted heavy process → dev server died every 25 s until run under a grant.
3. Kernel agents had loosened checks; caught by an independent audit (cheap and valuable).
4. Some agents' ended turns while waiting in the capacity queue; briefs now say to wait.

## Resources
8 concurrent agents (Sonnet) peak, limited by 16 GB RAM; CPU ~4-6 of 10 cores.

## Long-term speed recommendations (unchanged, plus)
1. Independent audit step before accepting green from any agent that edited tests (cheap, caught 5 real weakenings).
2. Contract-level addressing for UI tests (data-action-id) so shell reworks don't break e2e.
3. Incremental hub build + fleet offload (see noon report); per-agent output dirs; stable shared caches outside ticket folders.
4. Transient compile-break resilience: build queue that retries on others' in-flight edits (done in the hub build; generalize in `repo` cargo runs).
5. Test authors own a "product defect vs harness" verdict per failing step, with file:line, before changing anything.
