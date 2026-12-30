# ⏸️ The automatic heals leave deliberate stops alone

Stage `~/.local/share/semio/paused-heal-leaves-deliberate-stops-stage`, **PREPARED: lands only after the user says yes.** 12 files, bases = live on 29 December, `deletes: []`. Live untouched, gate number not raised.

## Rule
- A stopped process with a controlling terminal (`terminal`) or a tracer (`traced`) is never signalled by an automatic heal. The mesh plan `meshPausedPlanV1` lists it in `terminal` or `traced` (warden hold first, then tracer, then terminal), at any age and pressure.
- The self-heal says each once (`outcome: left`, `paused.terminal` / `paused.traced`, en and de) after the usual 15 s; the healer sidecar audits it as `held`, not as `failed`.
- The verb `resume` with a pid still resumes it (no change to `meshResumeV1`).
- **The fleet healer too.** `healPlanV1` (`resume-agents`) calls that verb by pid for every stop older than 60 s. Without a filter there, another machine would have resumed what the local heal left. Filtered in `🟨️.mjs`, the Rust twin and the oracle. It does not list the skipped ones; `status` shows their flags.
- On Linux the tracing stop `t` now appears in the census (before it was not listed at all), so the verb can also reach such a process there.

## Cost
An agent started from a terminal and paused by macOS under memory pressure is no longer woken automatically; so are its children that keep the terminal. No reliable way to tell it from Ctrl-Z was found: in both the shell takes the terminal back, so the foreground mark does not decide (reasoned, not measured). Services started by launchd or systemd have no terminal and are woken as before.

## Measured (this Mac, own `sleep` processes only)
| Case | `stat` | `tty` |
|---|---|---|
| stopped, no terminal | `Ts` | `??` |
| stopped under a pseudo terminal | `Ts+` | `ttys002` |
| traced (`PT_TRACE_ME`), running | `SXs` | `??` |
| traced, stopped | `TXs` | `??` |

## Not checked
- Linux: `?` / `pts/N` and `t` are taken from the `ps` documentation as known; no Linux machine was read.
- A real debugger (lldb) attach; only `PT_TRACE_ME`.
- Rust: not compiled, no `cargo` run. No type check. Nothing queued.
- The mesh main test (banned), every healer test but the two named below, and the merged texts (merged only).

## Evidence (scratch mirror)
| Run | Result |
|---|---|
| New fixtures and tests on live's programs: `🛟️paused.test.ts` (4 new or changed) | 0 pass, 4 fail |
| The same, healer fixture test | 0 pass, 1 fail |
| The same, both Python oracles | mesh 16 mismatches, healer 2 plan cases |
| Stage: `🛟️paused.test.ts` whole file | 7 pass, 0 fail |
| Stage: healer "fixture is valid" and "python oracle" | 2 pass, 28 filtered out |
| Stage: Python oracles | mesh 170 checks, 0 mismatches; healer exit 0 |

Logs: `🗑️generated/paused-heal-{red,red-healer,green}.log` (the green log predates the last test line, which passes the kill port; the file passed again after it).

## Merging
`git merge-file -p` (`paused-heal-merge.py`): no conflict with `mesh-41-joined-stage` (5 files), `healer-collect-pause-stage` (4), `healer-check-before-replace-stage` (1); merged `.mjs` parse, merged JSON loads.

**If gate 41 lands first or with it** (by reading, not run): its installed-form test pins an outcome per exported function, so the new export `meshStopFlagsV1` needs a row in `📦️calls.json`; its `🔢️gate-text.json` checksum of the installed files must be recorded again; and whether this change needs a gate number of its own is the main session's call (not raised here).

Scripts: `paused-heal-{fixture,code,mirror,merge}.py`.

`landing-renews-tools.py`: **renews the tools** (2 of 12 files: the mesh `🟨️.mjs` and its schema), so a landing makes every worker build its tools anew.
