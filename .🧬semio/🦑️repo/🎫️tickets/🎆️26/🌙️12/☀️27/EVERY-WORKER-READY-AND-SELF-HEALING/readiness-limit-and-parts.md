# 🚦️ Repair without waiting, retry limit, "ready" asked for a capability, kept offer (30/31 December)

Four stages in `~/.local/share/semio/`, none landed by me.

| Order | Stage | Based on | Files | Sum |
|---|---|---|---|---|
| 1 | `a-repair-does-not-wait-for-every-file-stage` | live | 8 | `38cf23f4cdc378253f264de42899caac54c9b7b5d5e8aec2a2c6774b4e3018fa` |
| 2 | `a-held-stage-keeps-the-retry-limit-stage` | after 1 | 9 | `7c3d0b99d34682eb938ccdad0b9eaf3d25f9da7c7175250da6a32aca385157f1` |
| 3 | `ready-is-asked-for-a-capability-stage` | live, alone | 7 | `7a99afff9abbe9223bdf4721ae25bf0e4145cc85aeb5a08479b72385dc23c07c` |
| 4 | `a-worker-keeps-what-it-offered-stage` | after 1 and 2 | 4 | `f8f5f2e9bd886e1131ed515d425686d33230a2419eb637b2457acb9458f7b2ed` |

All four rebuild the tools on every worker (`tools-closure.py stage`); `stage-reach.py` says clean for all four: the shared readiness schema, which two Rust programs embed, keeps live's bytes (new values in `🚑️early-repair/🧬️schema` and `🩹️degraded/🧬️schema`). Obsolete sums of the repair stage: `f5de16c2…`, `8c340d49…`.

## Repair does not wait for every file
- g1-m18: `dependencies` waited for the replica backlog (156 files; its one run came at 0).
- A stage whose need (same name) is missing runs after 10 minutes of waiting files. 2,000 files or more keep the old rule, a stalled sync keeps its fault.
- After a failed early run the wait doubles from the second failure on, up to 20 minutes (runs at 10, 20, 40, 60, 80). Failures are counted apart, never as attempts; never two runs at once.
- The wait and the count lie in the role's local state and survive restarts. A wait not seen for 5 minutes, or with times in the future, begins anew.
- A passed early run is remembered: inputs that change while files still wait count as unproven (capabilities withheld) until the stage ran again.
- A waiting degraded worker says what it waits for, appended to the texts of `reason` (300 characters); the code stays one that live knows.
- `R/🟦️.ts`: 18 lines added, 7 replaced.
- What else can start the stage: every start passes the backlog check of `readyDecideV1`, except the adoption of a run already in flight, the green heal (stage `repo-mcp` only) and a queue that reads 0 or unreadable (then the normal back-off rule).
- Left out: looking whether an input of the stage is among the waiting files. `queue.blobs` holds checksums in path order, the published heads are journal positions; I found no cheap local way. A changed lock file that still waits when the early run ends leaves older packages counting as right until it arrives.
- Unchanged: an incoherent manifest/lock pair counts as current for up to 15 minutes (lock hold). Not verified: that the real `dependencies` run writes nothing into a partition that is in use.
- The first text had a fault: from the second failing early run on it started the stage every 30 s, 52 starts in the 45-minute case (now 3).

## Retry limit under a held stage
- Fault (test against live): the record had no due time, so a failed `dependencies` had no limit. Not endless: the loop yielded until its last success was 7 days old (retry after 168.00 h instead of 30 min). It needs such a success; without one the loop does not yield at all.
- Cure: under a hold the record carries the due time of the failed stage whose missing need withholds a capability; its texts name stage and attempts. No new field. The held stage is never started.
- Also changed: an overdue, yielding loop polls at the idle poll again, not every 250 ms.
- It is not what held g1-m18 (`refreshing: true`, which the yielding loop does not publish).

## Ready asked for a capability
- Plan funding and plan producer need `graph`: a peer counts only while `readyOfferedOfV1` offers it.
- Herd left as it is: it asks whether a peer of the same digest has built `workspace`, which no capability says. Open: a peer that is ready in part, or refreshing, still counts as "published".
- "ready in part: tools, cargo …" not built: `fleet status` and `why-not-ready` are also rendered by Rust (`🖨️render/🦀️.rs`, `📝️worker-report/🖨️text/🦀️.rs`, `🩺️why-not-ready/🦀️.rs`), which would need a new `{offered}` field. To do there: `{offered}` = capabilities not withheld, "ready in part: {offered} (withholds: {withheld})" / "teilweise bereit: {offered} (hält zurück: {withheld})" in the schema texts.

## A held `native` whose inputs change
- Live stays ready: `native` already stale; `native` current then stale on a role that started ready; both with a restart.
- Live does not: a role that started before the worker was ready, or one that restarts and cannot read its published record, is not ready with everything withheld until the probes answer (`R/🟦️.ts` 1039 and 1126 of a17bf97d, `🩹️degraded/🟦️.ts` 28).
- Stage 4: the offer follows what the role published on its own evidence, else the carried proof within 30 minutes and the same generation. A failed probe withholds at once.

## Old readers
Checked: `📐️observation/🦀️.rs`, `🩺️why-not-ready/🦀️.rs` and `🟦️.ts`, `🩺️workers/🦀️.rs`, `🩺️attest/🚦️readiness/🟦️.ts`, `📥️adoption/🟦️.ts`, carried proof; the two last TypeScript ones check the whole `Status` schema, therefore no stage publishes a new field or code (stage 1 tests each record against a pinned copy of the old schema).

## Test processes left behind
The main loop test `🚦️ready/🧪️tests/🟦️.ts` leaves 7 to 8 `bun` processes per run where the sandbox refuses `ps` (live's text too: 7 in one run). The loop cases of these stages left none.

## Evidence
- Tests only in mirrors of the live tree under the write lock, `bun test` one file after another: all files of `🩹️degraded`, yield limit, held stages, refresh, carried proof, kept failure, repeat pause, plan funding, plan producer, herd, the early-repair files, and the loop files naming the record (main loop test, host-starved, blocker report, source transient, provider missing, crash record, case capability, dependency capacity, backoff inodes, fault, source in flux, stage scope).
- On every stage combination: all green except the main loop test (65 of 76, live's names) and host-starved (7 of 8, as live). The official main loop test of `8c340d49…` was 76 of 76 (main session).
- Red on live: the 23 early-repair loop cases; the held-stage retry cases of the yield limit and the vectors; one case each of plan funding and plan producer; 4 of the held-`native` cases for stage 4.

## Not run
- No type check, no build, no Rust test, nothing on other machines.
- Other test files under the readiness folder than those named.
- `posix_spawn 'ps'` is refused in the test sandbox: 11 cases of the main loop test and 1 of host-starved are red on live as on the stages; the refusal is asynchronous, so a twelfth case is hit in some runs.
