# 🧪️ The installed programs under the lane policy and the registry rules (30 December 2026, 20:10, hub)

Scripts: `native-trial.py` (scratch checkouts), `ledger.py` with `judge.ts` (one ledger, two judges). Own copies of the installation, lease, scheduler and capacity folders; the kernel refused writes elsewhere; self-install off. The capacity folder must lie below the home folder: the program refuses one below the world-writable `/private/tmp` (`ledgerUnavailable`), which spoiled the first five rounds.

## Which lane does the installed gate use? (measured, 32 GB hub, empty ledger)

Available - floor - spare = pressure charge 2,457 + lane.

| Program | live policy | new policy |
|---|---|---|
| 22 December (f13dd8) | 4,505 = 2,457 + 2,048 | 2,713 = 2,457 + **256** |
| 21 December (41db3e) | 4,505 | 4,505: keeps its own 2,048 |

The program of 21 December uses the policy it was built with, today already: it reports a floor of 3,276 MB on 16 GB (20 %) while live has 2,457 (15 %).

## One ledger, 8 services, a build, waiting calls of 256 and 512 MB (declared 16 GB)

| Build books | Judge | 256 MB | 512 MB |
|---|---|---|---|
| 5,600 | program of 22 Dec, new policy | admit, light lane | admit, fits |
| 5,600 | TypeScript, new policy | admit, light lane | admit, fits |
| 6,300 | program of 22 Dec, new policy | admit, light lane | wait, memory |
| 6,300 | TypeScript, new policy | admit, light lane | wait, memory |
| both | program of 21 Dec, new policy | wait, memory | wait, memory |

## Calls, exit 0 in all twelve, answered natively, no word of a stale contract

`tools exec python -- -c` and `tools exec rustfmt -- --version`, both programs, each with live's files, the new policy, the new registry.
- New registry: `python -c` is booked as `tool-query` 512 MB by both programs; with live's it is `command`, 1,024 to 2,048.
- New policy: the formatter books 256 with the program of 22 December, 512 with that of 21 December.
- `tools list`, `session list`, `mcp`, `exec --light`: the same answers and exit 0 in all three checkouts.

Not covered: `capacity run`, `cargo` and `test-file` through the TypeScript side (it finds its way from the linked checkout back to live).

## Correction, 20:25

41db3ec7 (21 December) is the SYNC program of the workers (worker-readiness, `installed-programs-2026-12-30.md`), which also lies in the hub's `repo` folder. That any worker uses it as its `repo` command is not shown. The workers' `repo` commands, as far as reported, are of 22 December or later, and none is byte for byte f13dd8e5; that they behave like it is inferred. The columns for 41db3ec7 therefore show what a program does that does not take the live policy: it goes on with its own and refuses nothing.

## Addition, 20:32: `capacity run` was not only "not covered", it FAILED in every round

`capacity run` ended with an exit code other than 0 (or by timeout) in every round, with both programs and in every checkout, the unchanged one too; so did `test-file --dry-run` wherever it was called. Message where read (round 9): `attempt to write a readonly database`. `capacity status` failed in some rounds ("report budget reached" where read) and passed in others. Probable cause, not proven: the TypeScript side goes back to live, where the kernel refuses every write. So this trial says NOTHING about whether `capacity run` works with the new policy and registry. The "twelve calls, exit 0" are `python -c` and `rustfmt --version` only. The check after the landing (`installed-repo-answers-small-calls-stage`) therefore calls `capacity run` as well.
