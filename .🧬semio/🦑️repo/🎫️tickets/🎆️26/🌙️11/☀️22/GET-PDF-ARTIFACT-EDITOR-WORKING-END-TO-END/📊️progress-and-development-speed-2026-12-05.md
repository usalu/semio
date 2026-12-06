# PDF editor: progress and development speed (2026-12-05 evening)

## Where it stands

| Stage | Result |
|---|---|
| Native gates (`acceptance.ts gates`, r39) | **9/9 checks, 5/5 verdicts.** All PDF Rust suites pass, including the 1.4/1.7 history-edit laws. |
| Browser plugin build (wasm) | **Passes (r45).** This is the first green build of this session, after 7 failed attempts that were all caused by build tooling. |
| Browser matrix (`acceptance.ts e2e`, r45) | **611 pass / 187 fail.** The six third-party oracles pass (they validate every saved PDF). |
| Connected release (Hub, signed catalog, two-peer journey, agent export) | Not run yet. It is waiting for a green browser matrix. |

Per suite in r45 (pass/fail):

| Suite | Pass | Fail |
|---|---|---|
| journey | 42 | 2 |
| content | 234 | 60 |
| document | 74 | 48 |
| annotations | 146 | 40 |
| views | 108 | 36 |
| protected | 7 | 1 |

## The one remaining blocker

Almost all browser failures come from one framework defect. The wasm guest livelocks on a plugin command. After a few edits, and especially after a refused action, every guest turn answers `more-work` with no progress, and the command holds the actor lane until the host refuses it after 300 s (`plugin.command-ingress-stalled`). Later steps then queue behind it and cascade into failures.

- Evidence: [📓️document-suite-r45.md](📓️document-suite-r45.md) and [📓️content-props-de-r45.md](📓️content-props-de-r45.md).
- The same stall is recorded for WFC and process in other tickets, so it is not PDF-specific.
- An agent is building a native reproduction (10+ sequential commands, including refusal → valid edit) and then fixing the reactor command-ingress turn ([📓️command-ingress-livelock.md](📓️command-ingress-livelock.md) once written).

**Expected finish:**
- Native fix: about 2–4 h. Each native compile/test cycle takes 30–100 min on this host.
- Wasm rebuild: about 2.5 h.
- Full browser matrix: about 3 h.
- Connected release: about 2 h.
- Realistic completion: ~10–12 h, if no new tooling regressions land.

## Problems faced and fixed this session

### Product

- **History-edit snapshot custody:** restore/finalize was refused because `settle` always demanded two custody slots. 16/16 history-edit tests and the registered-edit conflict law now pass.
- **Dev storage event log:** every access re-read and re-hashed 122 MB, which stalled saves and catalog polls. It now uses an incremental index.
- **Details pane routing:** edits were routed to the focused window (`pdf.thumbnails`) instead of the Details window. Rail actions now carry their own window id.
- **Compile breaks:** a missing reactor import and missing `semio-framework-value` dependencies (two crates).
- **Harness:**
  - A shadowed variable in the connected probe.
  - The plugin catalog env var was missing.
  - Steps had no time limit, so a stalled command hung the suite forever; each step now has a 20-minute limit.
  - Wait windows were too short for the measured latency.

### Build and fleet infrastructure (all of it blocked PDF work)

- **Graph service:**
  - Startup crashed on a landing race, and the error text was hidden by truncation.
  - The warden livelocked by cancelling granted workers.
  - Owner checkpoints were lost on retry.
  - Successor handover was refused.
  - The phase label was stale.
  - Heavy-child registry mismatch caused a heap overrun (9.1 GB against a 6.5 GB grant).
- **Nx:**
  - Failed-task output was hidden.
  - Exit status 130 was misread as an interruption.
  - The owner executor swallowed errors.
  - Implementation drift was fatal.
- **Snapshot streams:**
  - Truncated streams were fatal; they are now recaptured with retry.
- **Tree and disk:**
  - A duplicate Cargo key broke every graph read.
  - Edit-health type breaks (15 files).
  - The sealed-command closure pulled in the graph loader.
  - Stale wording and path tests (about 25 tests).
  - The disk hard watermark was hit; 25 GB of stale ticket output was removed.

See [📊️status-2026-12-05.md](📊️status-2026-12-05.md) for the linked audit notes.

## Resource use

- **Agents:** 30+ Sonnet and Haiku agents have run this session, usually 2–5 at once.
- **Host:** the 16 GB Mac is the binding constraint. One wasm build or native test run takes ~5–7 GB, and the shared graph service takes 3–7 GB. The host also runs fleet remote builds for peers.
- **Parallelism:** running more cargo or browser jobs in parallel made everything slower (swap reached 17 GB, and the warden suspended and cancelled jobs). The effective maximum is about one heavy build plus one browser or test run.
- **Fleet offload:** offload to the fleet was unavailable (the single-flight cache was unreachable and the fleet store was full), so the fallback was native tools.
- **Now:** about 58% of memory is free, with 23 GiB of disk.

## Clean long-term development-speed improvements

1. **Immutable per-run implementation.**
   - Today: every command pins the source cut it started with (a source snapshot), but tasks and children still execute repo tooling from the live tree. Any peer edit to tooling fails or restarts 60–140 min builds. 5 of 7 plugin build failures were this.
   - Target: execute owners and children from the pinned snapshot, and treat drift as information only.
2. **Atomic multi-file landings in the replica.**
   - Today: half-landed modules (a module without its schema, an import without its target, a dependency removed before its replacement) broke builds 4 times.
   - Target: publish related declarations, implementations and schemas as one generation (`repo land` already exists; make it the default for agents).
3. **A fast native law for every browser-observable behavior.**
   - Today: the command-ingress livelock was found only after a 2.5 h wasm build plus a 3 h browser run.
   - Target: a bounded-turn law (N sequential commands, refusal → valid edit, each settles within K turns) runs natively in minutes and would have caught it.
4. **Incremental wasm builds and a shared fleet unit cache that works.**
   - Today: 1,366 units were compiled cold locally in 141 min; only 1 unit came from the fleet.
   - Target: relocatable unit keys (portable virtual source root), a reachable single-flight cache, and fleet store headroom.
5. **A graph plan computed once per cut and shared.**
   - Today: graph planning took 45–90 min per command under churn and memory pressure.
   - Target: publish sealed graph generations per cut and have every command reuse the newest valid one; bound the slice worker heap within its grant.
6. **Failure output first.**
   - Today: failures were hidden by output truncation and by swallowed errors (the Nx footer, `.catch(()=>undefined)`, 300-char cuts).
   - Target: every refusal names its file, writer and phase, in en/de. Make "no silent catch" a lint rule.
7. **Bounded waits everywhere in harnesses**, with a typed timeout verdict, so one stall can't consume a whole matrix.
8. **Per-machine capacity awareness for agents.** Expose one "can I start a heavy job now?" answer, plus a queue position, so agents don't oversubscribe and trigger swap or warden cycles.
9. **Disk hygiene by default.** Garbage-collect ticket `🗑️generated` folders and component run directories by age and holder, before the hard watermark is reached.
