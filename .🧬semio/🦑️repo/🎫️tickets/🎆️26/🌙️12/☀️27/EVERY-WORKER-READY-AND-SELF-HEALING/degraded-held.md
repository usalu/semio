# 🩺️ `why-not-ready`: a held stage is said to be held

Stage only: `~/.local/share/semio/degraded-held-stage` (11 files, bases = live on 29 December). Nothing landed, nothing run on the hub.

## Fault

A degraded stage with a `holds` row in state `held` was said to "keep failing" and be "retrying in the background", with an old fault and an empty "withholds ,".

## Change (all under `🚢️fleet-status/`)

- `🩺️why-not-ready/`: `🔣️.json` (kind `degraded-held`, texts), `🟦️.ts`, `🦀️.rs`, `🐍️.py`, `🧪️cases.json` (5 cases), `🧪️tests/🟦️.ts` (store reader with a hold, 16 kinds).
- A held stage: "ready; stage {stage} is held on purpose ({reason}), nothing is retried", plus "last fault of <date>" from the timed run, or "last recorded fault" from the record when no timed run has a cause.
- A failing stage without a hold: the same sentence, with the next attempt's time when the record has one. Nothing withheld: the part is left out.
- `repo fleet status` does not print this sentence, so there is no function to share. It did print "(withholds: )": new state key `workers.state.readyDegradedNothing` in `🟦️.ts`, `🖨️render/🦀️.rs`, `📝️worker-report/🖨️text/🦀️.rs`, `🧬️schema/🔣️.json`, test in `🧪️tests/🏷️retired-state`.
- Only the ready path is changed. A worker with a held stage that proves no capability (`ready: false`) is said as before.

## Checked in a scratch mirror (pinned Bun, no `repo`, no preloads)

Red first: the new cases and the store test fail on the live code. With the change: why-not-ready and retired-state 18 pass, 1 fail. The failure, "a draining older process of a restarted worker is not a live registration", also fails on the live code. The Python model agrees with all cases. Read-only against the real store, g1-m07, m10, m16 and m21 now read `degraded-held`.

## Not run

The Rust change is not compiled or tested. No hub test, no type check. To queue: `degraded-held-tests.sh` (TypeScript) and `degraded-held-rust.sh` (`stage cargo test` of the fleet command and fleet status crates).
