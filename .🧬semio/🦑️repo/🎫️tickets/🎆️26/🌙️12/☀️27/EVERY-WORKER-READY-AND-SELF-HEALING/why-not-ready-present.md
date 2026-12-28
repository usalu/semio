# 🩺️ why-not-ready names the present obstacle

Stage `~/.local/share/semio/why-not-ready-present-stage` (not landed). `after`: `held-diagnosis-stage`, `receive-only-finding-stage`.

## Which implementation answers today
`repo fleet why-not-ready` is answered by the **installed native binary** (profile: `dispatch.native`, 29 ms, no Bun). The Rust reader includes `🔣️.json` at compile time. Native installs are held, so **landing changes nothing visible in `repo fleet why-not-ready`** until a new `repo` is built and installed. Only the TypeScript reader (imported directly, tests) behaves as described here. `repo fleet status` routing was not checked.

## Older stages (none is live)
- `why-not-ready-held-stage`: not live. It overlaps `held-diagnosis-stage` on the refusal line, so landing both conflicts; drop it.
- `why-not-ready-baseline-stage`: its staged file equals its base (nothing to land).
- `held-diagnosis-stage` (passable hold reads ready and names the stages) and `receive-only-finding-stage`: queued, not live. Both touch this folder, so this stage is their three-way merge plus the changes below. Conflicts were resolved by hand.
- `common-batch-7-stage` holds none of these paths.

## Verdicts
| Case | Sentence now |
|---|---|
| Held stage, later stage waits for a launch proof | `stage native is held (…) until the operator releases it; stage dependencies waits for it` |
| Old fault of a stage held since | not a disk, memory or stage blocker: `…its failure 117 h ago is not the present obstacle` |
| Degraded stage that is held (m16, m18) | `ready, but stage native is held … has not run since it failed N ago` instead of `keeps failing` |
| Stale record, sidecar fresh, `build-agent` waiting or off, or gate parked | `the replica service is alive but does not start the build agent … repo fleet mesh call <origin> status shows the synchronisation switch`; goes ahead of `receive-only` |
| Stale record, machine alive, no such proof | `ALARM <origin>: the readiness loop is not running: its record is N old …` |
| `loop-failed` | the refusal text of the record (cut to 600 code points) |
| Passable hold | from `held-diagnosis-stage` |
| Ages | `(record N old)`, `(decided N ago)`, last cause `(N ago)`; minutes below 120, else hours; also on scheduler sentences |

`attest.json` `sync` and `activity.json` `stage` are not used as evidence.

Rust only: it now also reads the healer's `sync-held` record, which it lacked before.

Limits:
- The held-wait verdict needs the record's `tail` to say `waits for a current launch proof`.
- A sidecar record has no "waiting since", so the sentence states the age of the record.
- `retired` and `probation` sentences carry no age (no timestamp in the evidence).
- `receive-only` keeps its own minute wording.

## Files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/`, staged)
`🟦️.ts`, `🦀️.rs`, `🐍️.py`, `🔣️.json`, `🧪️cases.json` (13 new cases, new `stores` section, ages in existing sentences), `🧪️tests/🟦️.ts`, `🧪️tests/🦀️.rs`.

The `stores` section has the required case: `attest.sync` false with a healthy loop reads `ready`.

## Checks
| Check | Result |
|---|---|
| Python oracle run directly on the staged cases | exit 0; 58 cases, 0 differ, 16 kinds (covers `cases` only, not `stores`, `lastCauses` or `schedulerKept`) |
| TypeScript tests, red before | **not run**: no result; the overlay was still being built when the run was ended |
| TypeScript tests, green after | **not run** (TypeScript was edited last and has never executed) |
| Typecheck | **not run** |
| Rust | **not compiled** |

So no new case has been shown red or green. The stage test processes (5377, 5382, 5639, 5674) ignored SIGTERM for minutes and were ended with SIGKILL; the overlay `~/.l/3f08/st-agent-c73da4` may be half built.

## One command for all test files of this stage
```sh
cd /Users/ueli/Documents/semio && nice -n 15 repo stage test ~/.local/share/semio/why-not-ready-present-stage -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️tests/🟦️.ts"
```
This is the only TypeScript test file of the stage. `🧪️tests/🦀️.rs` needs Cargo (`repo stage cargo`), not part of this command.
