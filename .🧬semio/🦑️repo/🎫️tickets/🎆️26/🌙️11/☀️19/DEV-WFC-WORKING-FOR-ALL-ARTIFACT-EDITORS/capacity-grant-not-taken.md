# Capacity grant never taken up (pid 32283, 2026-12-22)

## Outcome

- The root cause of the freeze is **not proven** and not fixed. The leading assumption is a pending macOS permission decision (see "Second freeze" below).
- A safety net was added in the warden. It is tested, but **not yet live** (see "Activation").

## Proven

1. pid 32283 ran the Rust `repo` binary (lsof `txt`), generation `5030672b`, built 10:51.
2. It was admitted at 21:06:57 after 2905 s: its stderr ends with the `shrunk` admission line (1963 MB).
3. It never reached `ledger.mark("capacity","end")` in `Session::attach` (`.cache/b/r/m/timing/cargo-phases.jsonl` holds `store begin`, `store ready`, `capacity begin` only). It had no broker socket and no jobserver FIFO.
4. The grant was never heartbeated: `revision` 1, `observedMegabytes` null.
5. Existing release rules could not free it soon:
   - `reclaim` / `reclaimHostGrantV1` "idle" needs a measured `observedMegabytes` and clocks written by the holder's own heartbeat.
   - `memory.unobserved` would lower the charge after 300 s, but `unitPeakMegabytes` 6139 is a floor (`Math.max` in `keptHostMegabytesV1`), so all 1963 MB stayed charged.
   - Only `wait.staleMilliseconds` (21600000, 6 h) or the death of the process remained.
6. The warden had no rule for this.

## Inferred

- The block is between the admission message and the `capacity end` mark: `Grant::prepare_child`, then `CargoArguments::configure` up to `Session::attach` (`⌨️command/🏃️run/🦀️.rs` around line 542). This assumes the ledger append did not silently fail.
- The thread was blocked rather than looping on custody: the custody loop polls the stop flag and ends after `custodyLostMilliseconds`, yet SIGTERM had no effect for 15 s.

## Ruled out by reading the code (not by a run)

- Ledger writer lock (`try_acquire`, `try_lock`): non-blocking. Retire and ladder loops: bounded.
- File watch and `Atomics.wait`: the Rust path uses neither.
- The two directory handles and four pipes in lsof: healthy launchers were observed to hold the same.
- Two grants in one instant: no shared blocking lock was found on that path.

## To pin it next time

Run `sample <pid> 5 -file <ticket>/🗑️generated/grant-not-taken/sample.txt` **before** ending the process. The stack of the blocked thread settles it.

## Safety net

New `🛡️warden/🕳️untaken-grant/`. In enforce mode each warden tick releases a grant, under the ledger lock, when all of these hold:

- `observedMegabytes` null and `revision` 1 (or absent),
- the grant file untouched for 300 s,
- the owner is alive, not stopped, has no child and no attached process,
- not retained, quiet, lent, nested, handed over, `graph-plan`, `interactive-service` or `unadmitted-run`,
- still true 30 s later (protects against host sleep).

The warden prints an en and de line naming grant, pid and megabytes. It signals nobody. An owner that resumes fails at its next custody check (grant vanished). A permanently frozen owner stays frozen, but holds no capacity.

Risk: a Rust holder that works in process for over 300 s with no child and no heartbeat would now fail. None is known; `graph-plan` is exempt.

The TypeScript warden was chosen because a Rust change could not be built or tested here (no cargo allowed). `🔣️policy.json` was not touched: the running Rust binary rejects unknown policy keys (inferred from its closed schema).

## Activation

- The running warden (pid 8069, code `fa2c2ca9…`, since 2026-12-20) does **not** hand over to new code. `warden.log` shows this failing before this change (`code=ed60d45452bc69da … reason=exited`, many times). Cause not investigated.
- The net becomes active when that warden stops (idle) and a new one starts, or when it is restarted. Nothing was restarted.
- Before this change a fresh warden would also have failed its source digest: `🛡️warden/🧬️schema/🔣️.json` listed the missing file `🧹️disk-watermark/🔌️real/🗂️directory-count/🟦️.ts`. That entry was removed. With it in place `hostWardenCodeDigestV1` threw `ENOENT`; afterwards it returns a digest.

## Tests

`bun test` on `🕳️untaken-grant`, `🤝️handover` and `🧬️source` tests: 8 pass, 0 fail.

- Cases: `🕳️untaken-grant/🧪️tests/🔣️.json`, judged against an SQL oracle (`bun:sqlite`).
- Loop law: before the loop change it failed (grant file still present); it passes now.
- The evidence grant file is judged untaken by the new rule.
- Not run: typecheck, the large warden suite, any Rust test.

## Files

Changed:

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts`
- `…/🛡️warden/🧬️schema/🔣️.json` (source inventory)

Added under `…/🛡️warden/🕳️untaken-grant/`:

- `🟦️.ts`
- `🧬️schema/🔣️.json`
- `🧪️tests/🔣️.json`
- `🧪️tests/🟦️.test.ts`

Added: this file.

## Undo

1. In `🔁️loop/🟦️.ts` remove the `createUntakenGrantWatchV1` import, the `const untaken=` line and the `untaken?.tick` line.
2. In the warden schema `Sources`, remove the three added entries: both `../🕳️untaken-grant/…` files and `../../🎫️gate/📜️receipt/🧬️schema/🔣️.json`.
3. Delete the folder `🕳️untaken-grant/`.

# Second freeze (pid 19380) and the wider picture

## Proven

- pid 19380 (same grid3d check, started 21:28:08) had only stdin, stdout, stderr and `holds/readers.lock` open, 0.01 s CPU and no child. So it stopped after `Store::hold` returned and before the run log was opened (`⌨️cli/🚪️entrypoint/🦀️.rs` from line 23 on).
- Many launchers hold `readers.lock` shared at the same time. The lock is not the block.
- It ended on a plain SIGTERM, as did pid 50162 (same check, started 21:45:48). Both were ended on the coordinator's request, after checking command and children. They had no signal handler yet; 32283 had one that only sets a flag, which explains why it ignored SIGTERM.
- The freeze is not specific to the launcher. In the grid3d and wfc3d sessions plain commands hang too, for example `ls` (pid 62284) on a folder under `~/Library/Application Support/Claude`, with no file opened.
- macOS had two dialogs: a SecurityAgent authorization for `system.privilege.taskport.debug` at 20:40:11 (requesting pid 56018, not identified) and a UserNotificationCenter window at 20:41:00.

## Inferred, not proven

- The processes of those two sessions wait for a macOS permission decision that blocks file access. For 19380 the next step after the hold is the first work inside `~/Documents`. For 32283 the reads just before cargo starts include `rust-toolchain.toml` under `~/Documents` (`nearest_pin`), although it had used `~/Documents` earlier in its life, which this assumption does not explain.

## What the logs can and cannot show

`/usr/bin/log show`, read only:

- 20:40:11: authd validates the debug right and starts SecurityAgent.
- 20:41:00: UserNotificationCenter makes a window key and donates to Spotlight. No line names the request or the requesting process.
- `tccd` messages from before 21:45 are no longer retained, so the window 20:41 and 21:18 to 21:28 **cannot confirm or refute** the assumption. Since 21:45 no tccd prompting line was found.
- The kernel lines `deny(2) file-read-metadata …/host-capacity/lock` also name healthy launchers and are not evidence.

## Debuggers

`sample 19380` (21:45) and one `vmmap 19380` were run before the instruction to stop. Both waited for authorization and were killed. authd logged no further taskport request between 21:45 and 21:52. The 20:40:11 dialog is older than both. No debugger must be used on this Mac by agents; this replaces the `sample` advice above with: record `lsof -p`, `ps -o stat,wchan,time` and the process start time.

# Design: say what the launcher waits for

Not built.

## Is it possible?

The launcher cannot ask whether a permission dialog is open. It can see that its first access to the checkout does not return. A thread blocked in that call does not stop other threads (inferred for this case), and stderr is already open, so another thread can report.

## Behaviour

1. Right after `hold_running_generation`, before `dispatch_installed`, start one probe thread that lists the checkout folder. The folder name comes from `PWD`, because `getcwd` may block too.
2. The main thread waits with `recv_timeout`. After 3 s without an answer it writes, in en and de, and repeats every 60 s:
   - `[repo] no answer for 3 s from <folder>; waiting for macOS to allow access (look for a permission dialog)`
   - `[repo] seit 3 s keine Antwort von <folder>; warte darauf, dass macOS den Zugriff erlaubt (nach einem Erlaubnisdialog suchen)`
   - On other systems the sentence says only that it waits for access to the folder.
3. An answer of any kind, also an error, ends the wait and the launcher goes on as today.
4. An interrupt ends the process with exit code 130.
5. The probe is the access the launcher makes anyway, so it opens no new prompt.

It covers a block at start (19380). A block later in the run (32283) is not covered; the warden net frees its capacity.

## Test

Cases, language agnostic (`probe answers after`, `notices expected`):

```json
{"thresholdMs": 100, "repeatMs": 200, "cases": [
  {"name": "answers at once", "answerAfterMs": 0, "notices": 0, "exit": null},
  {"name": "answers late", "answerAfterMs": 150, "notices": 1, "exit": null},
  {"name": "stays away over one repeat", "answerAfterMs": 350, "notices": 2, "exit": null},
  {"name": "interrupted while waiting", "answerAfterMs": null, "interruptAfterMs": 150, "notices": 1, "exit": 130}
]}
```

Rust law over `await_access(probe, clock, interrupted, report)`, plus one unix law with a real blocking access: the probe opens a FIFO for reading (it blocks like a pending prompt), the test expects one notice, then opens the writer and expects the wait to end. It fails on today's code because the launcher reports nothing while blocked. Third-party oracle: a Python script using `threading.Event.wait(timeout)` over the same cases, whose notice counts must match.

A rebuild of the native binary is needed to ship it.
