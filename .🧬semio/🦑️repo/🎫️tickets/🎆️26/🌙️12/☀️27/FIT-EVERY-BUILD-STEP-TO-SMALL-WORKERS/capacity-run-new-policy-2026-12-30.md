# 🧪️ `capacity run` with the installed `repo` and the texts of small-calls-have-their-lane-stage

30 December 2026, 21:30 to 23:12, hub (32 GB). Installed program: generation `f13dd8e5`. **It works**, control and new policy.

## Why the earlier trial failed

Found in the kernel's log: `bun` wrote live's `.🧬semio/🦑️repo/⚡️cache/implementation/partition.sqlite` (and `-wal`). The scratch checkout reached its code through links, so the TypeScript side took live for its checkout.

## The checkout used now

- Laid with would-promote.py's own build through gentle-copy (87,190 entries, 410 s), then the files the program reads natively were added as own files.
- Own home (the installed generation copied; the bun runtimes linked), own capacity folder per round, own `.🧬semio` store (empty before each round, filled by the program's own promotion), own `.cache`. Their `realpath` was checked before each call.
- Kernel rule for every call: no write outside the trial folder and `/dev`, **no read of live**, no TCP out. One exception: `/bin/ps` runs outside the rule (the scheduler needs it; setuid).
- The sealed policy of the copy has its check commands emptied, as would-promote does. No other text differs from live (round a) or from live plus the stage's `policy.json` and tool registry (round b).

## Results

| Call | a) live's texts | b) stage's texts |
|---|---|---|
| `capacity run --memory=64 -- bun --version` | exit 0, 64 MB | exit 0, 64 MB |
| `capacity run -- bun --version` | exit 0, 2048 MB | exit 0, 2048 MB |
| `capacity run --memory=20000 -- …` (waits; ended by the trial) | "**2048 MB** kept free in the light lane" | "**256 MB** kept free in the light lane" |
| `test-file --dry-run …/🧰️small-queries/🟦️.ts` | exit 0 | exit 0 |
| `capacity status` | exit 1, "report budget reached" | exit 0: 13506 MB available, floor 4096, 6697 spare, so lane 256 |

Booking lines (first call):

```
[capacity] admitted command: 1 job(s), 64 MB reserved (11310 MB available, 4096 MB floor) [step: fingerprint of the inputs]
[capacity] admitted command: 1 job(s), 64 MB reserved (11879 MB available, 4096 MB floor) [step: run of the command]
[capacity] admitted command: 1 job(s), 64 MB reserved (12449 MB available, 4096 MB floor) [step: fingerprint of the inputs]   (b)
[capacity] admitted command: 1 job(s), 64 MB reserved (11832 MB available, 4096 MB floor) [step: run of the command]           (b)
```

The new policy was really read: the program's own waiting line names a 256 MB lane, in a store that was empty before the round.

## Errors on the way (all from the trial's set-up)

| Message | Cause |
|---|---|
| `The runtime registry …/🚀️launcher/🗂️registry/🔣️.json cannot be read` | a file read natively was still a link |
| `Cannot read directory …/📌️runtime-pin: EPERM` | the same |
| `No sealed snapshot … promotion … did not finish within 215 s` (exit 75) | first promotion; passed on the next call |
| `build.scheduler.scheduler-could-not-verify-runner-process-identity` | setuid `ps` refused by the sandbox |
| `ConnectionRefused downloading package manifest typescript` | I had moved the copy's `.cache`, which holds its packages, aside before round b |

## Not proven

- **No test ran:** `test-file` was a dry run.
- **The registry's new rules were not exercised:** `bun --version` matches none. The earlier trial showed `tools exec python -c` booked as `tool-query` with them.
- One machine of 32 GB and one program. Nothing about 16 GB workers or their own builds.
- In every call the kernel refused 9 to 10 reads of live: `node_modules` folders of plugins that are links in the copy. The calls passed without them.
- Round a's `capacity status` did not answer, so the two status reports are not a pair.
- Booked outside the trial: each promotion took real memory on the hub under one 2,048 MB booking; its peak was not measured.

Scripts (hub scratchpad, `crt/`): `lay.py`, `run.py`, `fill.py`, `iterate.py`. The copy stays in `~/.local/share/semio/capacity-run-trial-2128`.
