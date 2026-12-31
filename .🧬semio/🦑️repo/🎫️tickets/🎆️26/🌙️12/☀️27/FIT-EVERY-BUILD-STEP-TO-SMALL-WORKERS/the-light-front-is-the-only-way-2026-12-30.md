# 🪶️ The light front is the only way (second stage, 30 December)

`~/.local/share/semio/the-light-front-is-the-only-way-stage`, 20 files (1 deletion), sum: see the last line. **Lands only after `mcp-light-front-r2-stage` and the watched trial.** Types were not checked; tests were run by hand (below).

**Base:** 18 files have r2's texts as base (r2 now 28 files, sum `2740960b…`; its front test changed at 23:59 and that change is taken over), 2 have live texts (the two `📦️binary/🟦️.ts`, docstrings only). `stage-drift` will complain until r2 is live; if r2 changes again, take the changed file again. `stage-reach` clean (contract, rust, native, worktree 0); it names the entrypoints file for the sync digest and one unsent copy of it on g1-m08. No new files.

## What it does

- Every `dev mcp stdio os` is the light front, also with `--help`. `SEMIO_MCP_LIGHT_FRONT`, its schema entry and its tests are gone.
- **Where the launcher cannot replace itself** (Windows, or `execve` refused) it now runs the front **in its own process**, with the preparer as a child. So no heavy way is left for Windows. It keeps the launcher's few loaded modules; the memory was not measured. **Nothing was run on Windows** (or Linux).
- `servePublishedMcpStdioV1` only prepares. `serveWarmMcpStdio` and `waitForMcpPublicationV1` had no production caller and are deleted with their tests.
- `.mcp.json` unchanged. `dev mcp http os` never used this path (no such stdio route; it runs the built program).

**The preparer's mark is closed.** It is no longer an environment variable but an argument (`--semio-mcp-preparer=all|admit`) that only the front adds to the preparer's command. Nothing inherits it; the preparer strips it from the server's arguments. A client's launch with an inherited `SEMIO_MCP_PREPARER=1` or `admit` gets MCP from the front (tested).

**Left over:** `servePublishedMcpStdioV1` still takes `nativeReply`, which a preparer does not use. Removing it moves positional arguments in many tests; a small follow-up.

## Tests as run (30 to 31 December, hub, load 38 to 55, by hand, no real server)

"r2" = the changed tests against r2's sources.

| Test file | With this stage | r2 | Copy |
|---|---|---|---|
| `🔀️exchange` | 9 of 9 | red: `launchMcpFrontV1` does not exist | safe |
| `🪶️front` | 39 of 39 | 39 of 39 (the added test is coverage) | safe |
| `🧾️publication` | 32 of 32 | 20 red, 12 green | safe |
| `capacity` | 2 of 2 | 2 red | safe |
| `publication-observe` | 19 of 19, three times | 10 red | hand |
| `publication-revalidate` | 10 of 10 | 9 red | hand |
| `publication-poll` | 15 of 15 | 14 red | hand |
| `🛠️dev` `mcp-build-only` | 3 of 3 | 3 of 3 | hand |
| `🛠️dev` `mcp-finite-model` | 6 of 6 | 6 of 6 | safe |

- **Safe copy** = `bounded-stage-test.sh` (reading live's text of a changed file is refused). **Hand copy** = `hand-mirror.py` in the no-write guard: there a module loaded through a package name reads live's text, so it is weaker. The safe copy refuses these files (`EPERM` on `leases/🧭️order`, reached that way).
- **observe, one red once** (18 of 19): `crash-after-a-swap-restarts-from-the-swapped-snapshot`, served expected `["v1","v2"]`, got `["v1"]`. The same case was green three times with nothing changed (23:22, load 38.5 to 38.8): load.
- **Three fixes the runs forced, all in the tests:** the path helper passed two ports the function no longer names (the port extraction refuses unused ones); one test still called the helper the old way; my staging test expected empty tool lists and a successful ping.

**The other tests of the search around the MCP server, the entry points and `🛠️dev`** (hand copy, stage / r2):

- Green on both: `progress`, `component-models/🚀️child` 13, `host-driver-policy` 7, `plugin-catalog-argument` 6, `client-journey` 13, `mcp-build-birth` 2, `cut-route` 5, `root-dispatch` 3, `retained-bootstrap` 1, entrypoints `restart` 1 and `🟦️` 13.
- Red the same way on both: `session` 1 of 8 ("Original parent Script process invocation required"), `serving-receipt` 1 of 2, `birth/🟦️` (will not load: "Present catalog owner has no regular source port"), `overlay-child` 2 of 2. Not compared with live; inferred to come from the copy.
- `🏗️staging/🧪️tests/🟦️.ts`: 44 of 45; the red one ("declared owners cover the generated mounts") can never be green in a linked copy. Its r2 run is red for the new reason.

## The staging test (point 4)

- **Already covered** by `publication` and `publication-revalidate`: order of build and admission, a failed build keeps the previous publication, cancellation. By the front's tests: a preparer that dies or is refused, no process and no lock left.
- **Missing:** what the client sees during a slow staging. Added: invented rows about 1 s apart, 200 MB of random bytes held, one failure. `ping` answers meanwhile (a tool list is held, not answered empty); every row and the cause are on stderr; the waiting call and the held list are told "unavailable"; `ps` (independent) shows the preparer holding the memory and then gone. Skipped on Windows.
- **As today:** after a failed first staging the session answers everything, `ping` too, with that error; the client's error says only `staging exited with status 1`; the cause in words is in the server's log (stderr), not in the answer.

## Proposal: stage only when an input has changed (no code)

**Today every first preparation of a session** (read, not timed):

| Step | Compared | Cost when nothing changed |
|---|---|---|
| catalogue | the receipt of its inputs; builds only when stale | reading inventory and receipt: already right |
| native program | nothing beforehand | dependency check, compiler setup (macOS), `rustc -vV`, hashing the compiler, the source closure fingerprinted **before and after**, a no-op cargo build under a capacity grant |

The client does not wait when a usable publication exists; the memory and the time are spent behind it.

**Smallest change:** in the preparer, before the native stage, ask `mcpBinaryFreshness(published)` (it exists: the record beside the program lists its sources; one `stat` each) and skip the stage when fresh. The catalogue keeps its own check.

**What it would miss:** a changed compiler, toolchain or environment, and whatever the sources record does not list (not checked: manifests and lock file). Safer and a little dearer: keep the existing identity (compiler and source fingerprint) beside the publication and build only when it differs; that still costs the fingerprint but no dependency step and no cargo run. I would take the second if the first session trial shows the no-op staging to be dear.

## Every test the search finds for this stage (official run after r2 has landed)

`touched-tests.py`, 30 December, 34 files (paths after `🔨️modules/`):

- `🌎️hub/🚀️local-bootstrap/🧰️mcp-process-support/native-scope.test.ts`, `🌎️hub/🧪️tests/🧱️foundation-source/🟦️.ts`, `🌎️hub/🧪️tests/🧱️socket-grant-command-source/🟦️.ts`
- `🌉️mcp/📡️stdio/`: `🎫️session/🧪️tests/🟦️.ts`, `🏗️staging/🧪️tests/progress.test.ts`, `🏗️staging/🧪️tests/🟦️.ts`, `🏗️staging/🧪️tests/🧾️publication/capacity.test.ts`, `…/🧾️publication/🟦️.ts`, `📦️component-models/🚀️child/🧪️tests/🟦️.ts`, `🪶️front/🔀️exchange/🧪️tests/🟦️.test.ts`, `🪶️front/🧪️tests/🟦️.test.ts`
- `🌉️mcp/🧪️tests/`: `🏛️host-driver-policy`, `📇️plugin-catalog-argument`, `🔭️publication-observe`, `🔭️publication-poll`, `🔭️publication-revalidate/serving-receipt.test.ts`, `🔭️publication-revalidate/🟦️.ts`, `🤝️client-journey`
- `📚️library/🎛️commands/`: `🛠️dev/🌱️birth/🧪️tests/{mcp-build-birth.test.ts, 🎮️cut-route.test.ts, 🟦️.ts}`, `🛠️dev/📸️cut/🌱️bootstrap/🧪️tests/root-dispatch.test.ts`, `🛠️dev/📸️cut/🔗️dependencies/🧪️tests/{overlay-child, retained-bootstrap}.test.ts`, `🛠️dev/🧪️tests/{mcp-build-only, mcp-finite-model}.test.ts`, `🧪️test/🌱️birth/🧪️tests/🟦️.ts`
- `📚️library/`: `🏗️build/🧷️format-stamps/🔄️reexec/🧪️tests/🛡️resilience/🟦️.ts`, `🚨️policy/🧭️entrypoints/🧪️tests/{🔄️restart/🟦️.ts, 🟦️.ts}`, `🧪️tests/{🎚️tool-configuration-ownership, 🔧️build-surfaces, 🧑‍💻os-dev-composition-ownership}/🟦️.ts`, `🧹️normalization/🧪️tests/📦️package-boundary-classification/🟦️.ts`

Earlier stage sum (before the record below): `dca4dd25…`, 20 files. Front test rerun after taking over r2's 23:59 change: 39 of 39 (safe copy, load 61 to 76).

## After the first stage landed (31 December, 00:13)

- All 20 bases equal live's present text; sum `dca4dd25…` unchanged.
- **A failed first staging is answered with that error, `ping` too, on live as well, with the front off.** Run at 00:15 against live's gateway with a staging that returns 1: `ping` answers before; after it `ping`, `tools/list` and `initialize` all get `semio-os-mcp is unavailable: staging exited with status 1`. The front serves through the same gateway, and r2 did not change its failure path. Not a fault of the front; only written down.

## A session that stays without a server (added 31 December, 00:2x)

**No record showed it** (by reading): a failed session keeps its front and the front's booking, `grants.json` publishes no label with spaces, the front's lines go to the client's log on that machine only.

**Added, in the front only:**
- One line in its log, once: `[semio-os-mcp] <time> this session has no server and gets none: <reason>, preparers started: <n>` (EN/DE). The reason is `staging-failed status N` or `preparer-ended status N|signal`; nothing of the session, no arguments.
- The front gives its booking back and books again, the same size, with the label **`mcp-server-failed`**. The existing writer publishes it: `origins/<machine>/grants.json`, `top[].label`; **the count is the number of rows with that label**, `ageSeconds` says for how long. It goes when the session ends.
- **Weak point:** `top` holds only the **8 largest** rows (on 30 December m02 had 8 grants and m10 9), and this row is small (the front's size + 64 MB). **The mark can well be missing on a busy machine**; a row that is there is true, no row proves nothing. A reliable count needs a new field in the published record, which is a change of the guard's record and was not made. A server that starts and then crashes until the gateway gives up is not marked. No new publisher, contract file or native input; `stage-reach` clean.

## The way back (one step; do not run without need)

```
repo land the-light-front-is-the-only-way-ROLLBACK-stage
```

20 files: live's texts of 31 December, 00:2x (the first stage: heavy way, front behind its switch, off), and the deleted fixture comes back. Its bases are exactly the texts of this stage (checked by script; `null` for the deleted file). `stage-drift` complains until this stage is live. `stage-reach` clean. **If this stage changes again, or one of its files changes on live after it landed, the rollback has to be made again.** Sessions keep the server they started with; the way back reaches new sessions.

## What shows what, in the first two hours

| Watched | Record | How good |
|---|---|---|
| Start time | the client's log of the server on that machine: `~/Library/Caches/claude-cli-nodejs/<project>/mcp-logs-semio/*.jsonl` (connect time in ms) | inferred: this hub has no such folder for `semio`; **nothing published holds a start time** |
| Memory per server | `origins/<machine>/grants.json` `top[]`: `operation` `interactive-service`, `bookedMegabytes`, `observedMegabytes`, `ageSeconds`; `memory.json` `subjects.top[]`: `megabytes`, `elapsedSeconds`, `pid` | published; the native server is a child of the front and counts in its tree |
| Answers that failed | single failed answers: only the client's log above (`semio-os-mcp is unavailable`). Sessions without a server: the label above | **no published count of failed answers** |

## Design, round of 31 December (main session's points 2 to 5)

### 2. One small file of counts per machine
- **Place (local):** `<host capacity directory>/mcp-front/tally.json`. **Publishing half (NOT built, to agree with worker-readiness):** `origins/<machine>/mcp-front.json`, written whole (temporary file, then rename) by the readiness service's metrics collector on the timer it already has for `unit-waits.json` (`sidecar/📈️metrics`, `publishUnitWaitsV1` is the pattern), only while the store is open.
- **Form, local:** `{"version":1,"atMs",…,"starts":n,"failed":{"staging-failed":n,"preparer-ended":n,"not-taken-over":n},"preparersRestarted":n,"failedAnswers":n,"startMs":[at most 50]}`. **Published:** the same without `startMs`, with `"startMedianMs"` and `"startLongestMs"`.
- Counts and milliseconds only: no names, no arguments, no contents.
- **Several fronts:** every change is read, changed and written under one exclusive lease of the lease module (`mcp-front-tally`), to a temporary file and renamed. No lost count, no half file.

### 3. Eight sessions at once
- **Today (read):** every front starts its own preparer at once. The builds inside are already shared (single flight, scheduled invocation by fingerprint), but each preparer is a whole process of its own that waits.
- **Design:** before a front starts a preparer it takes the exclusive lease `mcp-preparer:<checkout>` (the existing lease module, waiting in its queue) and gives it back when that preparer has ended. So one preparer per machine and checkout at a time; if it fails or dies, the lease is free and the next goes on. Each follower still runs a preparer of its own, after the first: it finds everything staged. A follower that waits answers the handshake as before; its server comes later by the wait.

### 4. Bookings
The front and its preparer book apart; the preparer's booking goes with its process. To be shown by a test with a real booking.

### 5. When the preparer leaves (from the code)
It waits `idleMilliseconds` = **120 s** after nothing is outstanding any more (`rest()` in `🪶️front/🟦️.ts`), then gets `retire` and its input is closed; after `exitMilliseconds` = 30 s it is killed. It stays longer while a preparation or a missing model is outstanding; every handover and model result starts the 120 s again.

## The preparer that ends with an error (found by the trial, mended)

- **Cause (read, then reproduced by test):** `📡️stdio/🎟️capacity/serving.ts` calls the root's service port from whatever event ends or begins an activity. An event of the client's input belongs to no capacity frame, so the port refuses with `Live Script service capacity required`. On a leaving client that error was kept and `close()` threw it. The same lost context explains the line in `trial-off.jsonl.err` (there the rebooking before a server start).
- **Mend:** the owner keeps the async context it was made in and calls the port there. Nothing is swallowed: a port that really fails still ends the preparer with its error.
- **Test:** `serving.test.ts`, two cases (activity ends, and begins again, after the client's input closed) under the real capacity frame.
- **Alone:** `the-preparer-ends-clean-stage` (4 files, sum `da49d97b…`, live's texts as base), in case the whole stage waits. The same files are in the big stage.

## Built in this round

- **Counts:** `🪶️front/📊️tally` (schema first), file `<host capacity directory>/mcp-front/tally.json`; failed answers are the JSON-RPC error replies sent to the client (one new optional hook in the gateway). The published half is not built.
- **One preparer at a time:** the turn is held while a preparer lives; a follower that waits is seen by a mark, and the holder then leaves as soon as it has nothing outstanding (checked every 500 ms), not after 120 s.
- **The mark `mcp-server-failed`** in `grants.json` stays as an addition.
- **Way back:** the rollback is remade for this stage (31 files, 7 of them deleted by it, sum `f8f8cc1f…`); same command.
- **Stage sum:** `bb49647a…`, 31 files, `stage-reach` clean. The earlier sums above are old.

## The mend goes first (31 December, 00:34)

- `the-preparer-ends-clean-stage`: 4 files, sum **`631d16b2…`**, bases equal live. The test now has both ends, retirement (a message of the front) and the client's input closing. It happens at **every** end of a preparer (seen in the long trial at retirement too).

## How long the preparer stays: now 10 s (second stage)

| | Measured (trial, hub, load about 50) |
|---|---|
| Tools there after the preparer was killed at work (a second start) | 9 s |
| A whole first start | 5 to 26 s |
| Peak of the preparer | about 290 MB |
| Front, server and launcher without it | 57 MB, one booking of 126 MB |
| With it, after ready | about 245 MB, preparer 175 MB, second booking 226 MB |

- **What the 120 s were good for:** a second request shortly after (a missing model, a changed publication) without a second start. Nothing else: whatever runs (a preparation, a model, a renewal) keeps the preparer anyway.
- **Choice:** `idleMilliseconds` = **10000**. A request that comes later pays a second start, about 9 s and at most 290 MB for that time; no build, because the second preparer only admits what is published. Against that stand 175 MB and a booking of 226 MB held for every session.
- **What 30 s would cost:** 20 s more of the same 175 MB and booking per start, to save those 9 s only for requests between 10 and 30 s after ready. No figure says such requests are common.
- **Shorter than 10 s** would cut into the pause between a handover and the first model request.

### Proven (00:37): today's way has the same fault

- Input opened before the capacity frame (as the root script's early input does), booking given back, a server start asked from an input event: on live's text the ordinary gateway answers **`semio-os-mcp is unavailable: the server exited with null`** after `Live Script service capacity required`. With the mend it serves.
- By hand: green 14 of 14; red 5 of 14 (retirement and leaving, each twice, and today's way). The first form of the two-end test did **not** reproduce on live (it opened the input too late) and is replaced.
- **Sums now:** mend `377797e3…` (5 files); second stage `e2186a51…` (32 files); rollback `73a4ab08…` (32 files).

## A session without a server tries again (main session's question, 00:4x)

| Case | Before (read) | Now |
|---|---|---|
| The server ends at once | the gateway fails for good: no tools until the session is started anew | the front prepares again after the same pauses (250 ms, 1 s, 4 s, 16 s, 60 s) and the gateway comes back |
| The takeover is refused | the preparer is ended and started again with the pauses; after the last one the gateway fails for good | unchanged, and a later good preparer brings the gateway back |
| The first staging fails | the gateway fails at once; nothing is watched, so nothing ever tries again | the same pauses, then given up |

- Between attempts the client is told "unavailable"; when the server is there it is answered again.
- A lasting reason is tried once per pause (1 + 5 starts) and then no more.
- **Open:** after the last attempt the front waits for a new publication **only if a publication was ever admitted** (there is something to watch). A session whose very first staging fails for good waits for nothing: the path of the publication is not known to the front without a preparer's answer.
- Tests: one per case, and one for the lasting reason. Results: see the last line of the page.

**The mend, official (00:45):** `the-preparer-ends-clean-stage` (`377797e3…`) OFFICIAL yes: `serving.test.ts` 14/0, `capacity.test.ts` 4/0. Live side OFFICIAL yes. Red on live's `serving.ts`: 9 pass, 5 fail.

## A cancelled call and a session that does not end (trial; not found yet, 00:52)

- By hand on live's text with the trial's invented server, one call cancelled, then the input closed: the gateway ends (12 ms), the light front ends (17 ms), the gateway on a real pipe with the root script's early input ends. **The gateway does not wait for the answer**, so no stage was written.
- The native server answers every request with an id, a cancelled `tools/call` too once it ends (read: `🧭️protocol/🎯️mcp-server/🦀️.rs` `dispatch`).
- Not covered by these: the `repo` program, the root script of `dev mcp stdio os`, the real preparer and capacity. `mcp-session-ends.py` was not run (it starts the real launcher on live; quiet time).

## The session that does not end: found in the native `repo` (31 December, 00:57)

The relay is the repo MCP front, which `repo dev mcp stdio os` puts between client and root script (`launch::plan`, `🔌️mcp/🛡️front/🦀️.rs` line 28 ff.). All in `🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/🧭️supervisor/🦀️.rs`:

| Line | What |
|---|---|
| 335 | a forwarded request is counted in `inflight` |
| 417 | only a **response** takes it off |
| 351 to 356 | `notifications/cancelled` removes a **queued** request; one already in `inflight` stays |
| 498, 499 | after the client's end the front finishes when nothing is queued or in flight, **or after `drain`** |
| 46 | `drain` = **600 s** |

So it is **not for ever: it is up to 10 minutes** (your 4 and 6 minute runs were inside it). Seen in a hung session: `repo` holds the write ends of the child's three streams, its own input has ended.

### Text for `native-release-list.md`

- **What:** a client that leaves must not keep its server for 10 minutes because of a call nobody will answer.
- **Where:** `🔌️mcp/🛡️front/🧭️supervisor/🦀️.rs`: (1) on `notifications/cancelled` take the id out of `inflight` too, after forwarding the line (a late answer is still passed on to a client that is there, and harms nothing); (2) `drain` of 600 s becomes a few seconds (5): after the client's end nobody can read an answer.
- **Test, language-neutral table**, backend that answers only what the row says:

| Row | Client does | Backend | Wanted |
|---|---|---|---|
| nothing open | call answered, input closed | answers | ends at once |
| open call | input closed while a call runs | answers after 3 s | ends when the answer came |
| open call, never answered | the same | never answers | ends after the drain, a few seconds |
| cancelled, no answer | cancel, input closed | never answers | ends at once |
| cancelled, late answer | cancel; the answer comes before the close | answers | the line passes, then ends at once |

No Rust change now.

### Can the front or the root script protect itself meanwhile? No clean way

The client's end does not reach them: `repo` keeps their input open and stays alive as their parent. The existing owner watch (`startScriptProcessOwnerWatchV1`) notices only that the owner process is **gone**. Nothing is built for this.

**Counts:** the front therefore **cannot see** that a session ended late or that a server outlived its client: for the front the session ends when `repo` closes its input. These two are not counted.

## State at 01:2x (31 December)

- **Retry and the rest of the round, run (safe copy, load about 60):** `🪶️front` 46/0, `📊️tally` 2/0, `🔀️exchange` 9/0. Making the retry work needed one more change in the gateway: a server that ends at once also ended the whole session; a session whose launch tries again now stays.
- A refused takeover is often recovered by the next offer of the same preparer, without a restart; the test refuses both offers to reach the restart.
- **Six model-copy cases were red once (00:42)** because the hub's free disk was just under its 32 GiB floor, so no private copies were made; green again later.
- **The mend is live (00:48)**; its five files equal live, their bases are updated.
- **Sum now:** `22e590bc…`, 33 files, `stage-reach` clean. **Rollback:** `3410d49d…`, 33 files, made against live after the mend.
- **Still open:** types; the official run of the touched tests (the list above is older than this round, the run prints what it misses); the publishing half of the counts.

## A first staging that fails for good: what the user meets (for the main session)

- **The answer:** after the handshake (which succeeds) every request, `tools/list` and `ping` too, is answered with the error `semio-os-mcp is unavailable: staging exited with status <n>`. The cause in words is only in the server's log.
- **When:** the front tries 1 + 5 times, with pauses of 250 ms, 1 s, 4 s, 16 s and 60 s between them, so at least 81 s plus six stagings. Between the attempts the answer is the same.
- **For how long:** **until the session is ended.** After the last attempt nothing is watched and no request starts another attempt, even when the cause has been mended. A new session stages anew and works.
- **Not the case** for a session that had a publication admitted once: it watches that publication and takes a new one.
- **To mend it** (no code written), one of: (a) the preparer names the publication's path in its `failed` message, so the front can watch it as it does for an admitted one (protocol field, preparer, front; nothing new to run while waiting); (b) the next client request after the last attempt starts one more preparation, at most one per some minutes (front and gateway only; also mends causes that need no new publication, such as a full disk). I would take (b), or both.

## DESIGN (read before the build): eight sessions, at most two preparations

**Rule:** a preparation that **began** after a session asked is valid for that session.

### Order without a clock
One file per **key** (below): `<host capacity directory>/mcp-front/prepared/<key>.json` = `{"version":1,"begun":n,"receipt":{"number":m,"outcome":"ok"|"failed",…}}`, changed under a short lease, written to a temporary file and renamed.
- A session that asks notes `ticket = begun`.
- Who prepares takes `number = ++begun` under the lease **before** the preparer starts.
- A receipt is valid for me only if `number > ticket`. No times are compared; times are written for people only. A lost file starts at 0 and has no receipt.

### A session's path
1. Ask: note the ticket, queue for the **turn** (the existing exclusive lease per key).
2. Turn taken. A valid `ok` receipt → give the turn back at once, claim, look, start: **no preparer**. Otherwise prepare, holding the turn until `ready` or failed, write the receipt, give the turn back.
3. One session, then seven while it prepares: the seven have ticket 1, so preparation 1 is not valid for them; the next in line prepares (2) and the other six take it. **Two preparations.** A session that asks during the second has ticket 2 and causes a third. (Sessions that asked before preparation 1 began may take it: it began after their asking.)
4. The preparing front or its preparer dies: the lease frees itself, no receipt with that number appears, the next in line prepares.
5. **Proposed in addition (your word):** a waiting session starts at once from the last `ok` receipt, if what it names is still there, and changes over when the valid one comes (today's "usable previous publication"). Then nobody waits for tools at all, except on a first build.

### The receipt (question 3): does one exist?
Publication records exist (the artifact record beside the program, the model heads, the catalogue's receipt), but **none says what to claim and what to start**. The receipt is not a second publication record: it is the preparer's handover (`McpPayloadV1`, today sent only through the pipe) written down, and it refers to those records by digest: program path and receipt digest, model heads with their stamps, catalogue source digest and root, checkout snapshot id, the claims (lease directory and resource), the watched publication, begun and ended.
- **Not** the leader's environment or arguments: only the variables the preparation **set** (models, catalogue, repository root) and the flags it **appended** to the arguments. The follower uses its own environment and arguments and lays these on top.

### Claims (question 1)
The follower uses the handover path that exists: **claim first, then look** (program there and its digest right, model folders there, snapshot held), then start. Anything missing or wrong = no receipt, so it queues and prepares. A claim can fail to protect only what was already swept; the look after the claim catches that.

### What must be equal (question 4): the key
Hash of: checkout root (real path), launcher script, build mode, `--catalog` root, `--catalog-target`, `SEMIO_PLUGIN_CATALOG`, `SEMIO_OS_MCP_BIN`, and the compiler variables `mcpPreparationEnvironmentV1` keeps (`CARGO_*`, `RUSTC*`, toolchain, build tool).
**Not in the key** (server only, stays each session's own): language, `--folder`, `--scopes`, `--principal`, `--auto-approve`, `--operation-policy`.

### Later: watching and models (question 5)
A follower watches what its receipt names. A change, or a model its server misses, **takes the same path**: ticket now, turn, a valid receipt that has it, else a preparer of its own, only then. So a publication noticed by eight fronts costs at most two preparations.

### After a lasting failure (decided)
Pauses 250 ms, 1 s, 4 s, 16 s, 60 s, 120 s, then every 300 s; at once when the key's file gets a newer `ok` receipt or a watched publication changes. A tool call meanwhile is answered with the reason in plain words, EN and DE: that there is no server, why (the failure's own message), and when it tries again. The mark `mcp-server-failed` goes; the counts file stays.

**One point I would change in the rule, please decide:** "failed → the next in line prepares" turns a lasting failure into as many preparations as sessions, one after another. I propose: a **failed** receipt with `number > ticket` is a result too; those waiting take it and go into the pauses together. A preparer that **died** without a receipt is taken over by the next, as you say.

### Tests (all with invented preparers, several fronts)
One and then seven while it runs → numbers 1 and 2, eight servers, two preparers; eight in the same instant → at most two. The preparing one dies in the middle → one waiting takes over. A ninth during the second → number 3. An input differs → its own key, its own preparation. A receipt whose model folder was removed → prepared again. A clock set back (times in the file rewritten) → same result. A key file from before with a high `begun` and an old receipt → not valid for a new asker.

### Additions to the design (five points, still no code; waiting for the main session)

**1. The key file is lost or damaged.** The file gets a random `identity` when it is made: `{"version":1,"identity":"…","begun":n,…}`. A ticket notes **identity and number**. Another identity than the noted one means the file was made after my asking, so **every receipt in it is valid for me**; an unreadable file is replaced by a new one with a new identity. A session makes the file, if there is none, before it notes its ticket. Test: one prepares, seven wait, the file is removed: still no more than one further preparation.

**2. A preparing front that lives but does nothing.**
- **Today's limits:** the script watchdog ends a process after `stallMilliseconds` = **600 s** without progress and without a live child (`🐕️watchdog/🧬️schema`), and warns after `quietMilliseconds` = 120 s. Ten minutes is too long for a waiting session.
- **Proposed limit: the same 120 s.** The holder raises a `beat` counter in the key file for every progress line of its preparer. A waiter that sees the counter stand for 120 s of **its own** waiting takes over: under the short lease it takes the next number and becomes the holder in the file. The others see a new number and wait for that one, so **one** takes over, not all. The hung preparation is not killed by the others; its receipt, should it still come, has an older number and is only used by whom it is valid for. The turn is therefore held **in the file** (holder, number, beat), with the OS lease only around reading and writing it; a holder that died is seen by its process being gone, at once.
- A preparation that is silent for more than 120 s but healthy costs one double preparation, never a wrong result. Whether a cold build is ever silent that long I have not measured.

**3. A receipt of one session starts programs in another.**
- The folder is the user's own: directory **0700**, files **0600**; a follower refuses a file or folder owned by somebody else or writable by group or others.
- The program must lie in **the follower's own** compiler store for its own checkout and mode (`pinned/<owner>/<mode>/<digest>/<name>`, computed from the key, not read from the receipt), and its bytes must hash to that `<digest>`. **The publication record beside the program names files, no digest**, so it cannot be the reference; the content-addressed place is.
- The receipt may only set the variables the preparation sets (`SEMIO_MCP_COMPONENT_MODELS`, `SEMIO_PLUGIN_CATALOG`, `SEMIO_REPO_ROOT`; anything else is refused) and only append the flags of the host policy.

**4. Per key, not per machine.** Two checkouts or two build modes have their own keys, turns and preparations, **at the same time**. "One preparer per machine" reads **"one per key"**.

**5. Old key files.** One small file (a few kB) per key; keys come from checkouts, modes, catalogues and compiler environments, so a toolchain update leaves one behind. Whoever writes a receipt removes, in the same folder, key files unchanged for **30 days** that have no live holder, with their lease files. Removing one that is wanted again is harmless: the new file has a new identity (point 1).

## Built to the design (decisions of the main session, 31 December, 01:2x)

- **A failed result that began after my asking counts for all who wait.** **One retry for all:** whoever took failed result number *m* asks for the one after *m* (its ticket **is** *m*, not "what had begun when my pause ended"). The first whose pause ends prepares *m*+1; the others, pausing a moment longer, find that preparation running or its result and take it. So eight sessions and three pauses cost four preparations. Only a preparer that dies without a result hands over.
- Pauses 250 ms, 1 s, 4 s, 16 s, 60 s, 120 s, then every 300 s, and at once when a newer good result appears or the watched publication changes. There is no last attempt any more. The tool call is answered with the reason and the time to the next attempt, EN and DE.
- **One per checkout and build settings** (one per key), not per machine.
- The label `mcp-server-failed` is gone; the counts file is the one way.
- A preparing front that lives and is silent for 120 s of a waiter's own clock is taken over through the file.

## Next stage, after this one (no code now): start at once from the last good result

A waiting session starts from the last `ok` result and changes over when the new one comes. Conditions:
- The session says in its log, and the counts file counts, that it runs on an **older version**.
- It changes over **between two calls, never within one**.
- A result **older than a day**, or whose tools the policy no longer allows, is not used.

## The published half of the counts (built)

- **Record:** `origins/<machine>/mcp-front.json`: `version`, `atMs` (written), `sinceMs` (counting since), `starts`, `failed` by reason, `preparersRestarted`, `failedAnswers`, `startMedianMs`, `startLongestMs` (`null` while no start was measured). No names, no arguments.
- **Where:** `🪶️front/📤️publish` (schema, fold, publish, timer of 300 s), written to a temporary file and renamed; nothing while there is no count, nothing for a torn one. In `sidecar/📈️metrics/🟦️.ts` only the import and one line beside the unit waits, same store gate and signal. The values are in a schema file no Rust file takes in.
- **Hole:** the timer runs in the readiness role, **and the hub has none**. The counts of the hub's own sessions are **not published**; on the hub one reads `<host capacity directory>/mcp-front/tally.json`.

### Added after worker-readiness read it

- The record carries **`countedAtMs`**, the time of the last count, beside `atMs`, the time of publishing: an old count published anew looks old.
- **Border:** `📤️publish` imports the counts, its schema and the host capacity folder only, never the front, preparer or gateway (a test reads the imports one level further).
- **Tools:** the readiness role imports these modules statically, so a fault while loading them would keep it from starting. **This stage needs `would-promote`, and so does every later change in `📤️publish` and `📊️tally`.**

## Landing in steps (31 December, 02:4x; this replaces "one stage" above)

| Stage | Holds | A user notices | A machine that has only the first half |
|---|---|---|---|
| **A** `the-light-front-is-the-only-way-stage` | everything of the front; `mcp/🟦️.ts` keeps the heavy way and also knows the preparer argument; `exchange` and `entrypoints` untouched | nothing: the switch stays off | step 1 is new files nobody loads; in step 2 the served way is unchanged |
| **B** `the-light-front-takes-over-stage` | `entrypoints` only (launch → `🚀️launch`), the launcher tests | every new session is the light front | one program file, no half |
| **C** later | the heavy way, the switch, the mark variable, `🔀️exchange` go (the former content of the one stage) | nothing | nothing starts them any more |

- **Counts and shared results:** the publishing timer arrives with A, but **B starts counting and the reading of shared results for real sessions**; in A only a session with the switch on uses them.
- **B does not land before the image test is green.**

### A lands in THREE steps (`landing-steps.py`, 31 December, corrected)

1. the new files;
2. `🚪️gateway`, the front `🧬️schema`, `🌉️mcp/🟦️.ts`, `📈️metrics`;
3. `🏗️preparer/🟦️.ts` and `🪶️front/🟦️.ts`.

**A machine with step 1:** new files nobody loads.

**A machine with step 2 but not 3** (old front, old preparer):

| Switch | What happens (read, not run) |
|---|---|
| **off** (every real session) | served exactly as today: the new `mcp/🟦️.ts` differs by one condition (the preparer argument, which no client passes), every value it reads is still in the new schema, and the new gateway's hooks are not set by the old way. **No harm** |
| on | works as the live front does: old exchange, old front, old preparer file, with the new serving file recognising the mark variable as before. One difference: the preparer leaves after 10 s instead of 120 s (the value is in the new schema) |

The publishing timer of step 2 finds no counts on a machine whose front is old, and writes nothing.

**A machine in the middle of step 3** (only with the switch on):

| Has | Old beside it | What happens |
|---|---|---|
| new front | old preparer | the preparer argument reaches the server, which refuses it; the front tries again and works once the preparer file is there |
| new preparer | old front | as before (it also reads the mark variable, so it still only admits) |

The pair "new front with old schema" can no longer happen: the schema is a step earlier.

### Way back, also in steps
- **B:** `the-light-front-takes-over-ROLLBACK-stage`: `entrypoints` and its two tests (one program file).
- **A:** first B's way back, then `the-light-front-is-the-only-way-ROLLBACK-stage`: restores the changed files in **one** step; it deletes nothing, the new files stay and nothing loads them.

### The image test
It gets its own lease registry in a light-line copy (`own-leases.py`), so it runs there; queued. It also kills the process that holds the claims while the image is retained: the image must go free.

**Sums (02:40):** A `7a80028d…` (33 files), its way back `ff0ec0d7…` (16); B `8b4743df…` (5), its way back `30168ecc…` (5). Test runs queued; nothing of this round in this form is green yet.

## Plan for C (no new code; after B is on every machine)

Removes: the heavy serving branch in `mcp/🟦️.ts` (and `serveWarmMcpStdio`, `waitForMcpPublicationV1`), the switch and mark variables (front schema keys `switch`, `environment`; what the front passes and the preparer reads), `🪶️front/🔀️exchange/🟦️.ts`, and the two-way forms of the publication tests (`paths.ts`, the unswitched fixture). The texts exist: they were the single stage before the split (kept in `~/.local/share/semio/the-light-front-C-material`, **not a stage**; it has to be rebased on what A and B leave).

In **two landings**, for the same reason as A:
1. C1: the changed files stop reading the switch and the mark (the heavy branch goes). The preparer argument is already what every front passes, so an older front works with it.
2. C2, when every machine has C1: the two keys leave the schema and `🔀️exchange` is deleted.

A user notices nothing. A machine with only half of C1: an older front with a newer serving file still passes the argument, so it prepares; a newer front with an older serving file is recognised by the argument.
