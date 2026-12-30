# Pressure rules of the automatic run (live in the tree, 23 December)

## Rules

- Demand: only what is missing to the mark of the level plus 1 GiB (`reserveBytes`); no minimum of 10 or 20 GiB. A hard level that is already back above the hard mark plus 1 GiB asks for the soft run. Above soft mark plus 1 GiB nothing starts, also inside the hysteresis band.
- Soft run (`--pressure=soft`): nothing used within 24 hours goes, in no area. The compiler gives only whole idle lanes: no unit hashes, incremental sessions, sealed wrappers or published outputs.
- Lanes (both levels): the last used lane of every configuration stays; configuration = workspace, build flavour and crate set; a lane whose record cannot be read stays.
- Hard run (`--pressure=hard`): compaction first; then dead temporaries, dead captures, unfinished stages, superseded generations; unit hashes and lanes in a second pass, only if still short. It asks the native collector for no volume, so that collector removes no lanes.
- Record: `<host capacity>/warden/last-automatic-run.json`, written before each removal; `repo cache status` shows it in English and German (native status: written, not built).
- Short of the mark: says how much is missing and names the largest holders (images, snapshot lanes, captures).

## Read-only plan of this machine (about 05:00)

Disk 228 GiB, soft mark 25 GiB, hard mark 13.5 GiB. Free today at plan time: **12.4 GiB, below the hard mark**. 16 and 12 GiB are simulated; image contents are real. This machine is a worker: its hard run may only take the temporary areas.

| Free | Level | Asks for | Would remove | Stays short |
| --- | --- | --- | --- | --- |
| today 12.4 GiB | hard | 2.1 GiB | 44 scratch folders, 15.6 MiB; compaction of `p-16c1dec9` | yes, about 2 GiB |
| 16 GiB | soft | 10 GiB | nothing: both lanes are the only ones of their crate set | yes, about 10 GiB |
| 12 GiB | hard | 2.5 GiB | 44 scratch folders, 15.6 MiB; compaction | yes |
| 12 GiB, if not a worker | hard | 2.5 GiB | pass 1: scratch 15.6 MiB, `bin/release` 93.6 MiB, 2 boot records; pass 2: 136 unit hashes 483 MiB, 1 published output up to 91 MiB, no lane | yes, about 1.8 GiB |

What compaction returns is not in the table: the image holds 4.1 GiB on the host and its volume uses 3.9 GiB, so about 0.1 GiB.

## Largest holders, which no rule above touches

| Holder | Size |
| --- | --- |
| `~/.l/3f08/s/{repo,repo-2,repo-3,main}` (snapshot lanes) | 4.8 GiB each, 19.2 GiB |
| `~/.l/3f08/x/p-16c1dec9/fixed.dmg` | 4.1 GiB |
| `~/.l/3f08/c` (captures) | 2.4 GiB |

The snapshot lanes are retired only when a build prunes its own lane pool; the collector does not count them. That is the next thing to decide.

## Snapshot lanes (23 Dec)

The collector counts `~/.l/<checkout>/s/<lane>` by the bytes only the lane holds (APFS private size). Measured: repo-3 12 MiB, repo-2 65 MiB, repo 68 MiB, main 4 MiB of 4.8 GiB apparent each.
One retention for capture and collector, `storage.retention` in `📸️snapshot/🔣️.json`: the newest lane stays; without pressure a lane goes after 72 h unused (or beyond 6 lanes, oldest first), under the soft mark after 24 h, under the hard mark after 12 h. A lane with a living reader or process and the incremental lane stay.
A lane goes with every file beside it under its own lease (`repo cache gc --pressure=…`), is recorded before it goes, and the next capture makes it again. A dry run with `--pressure` prints the lanes it would retire.
Basis (recorded, not measured again): a directory clone of 197,867 entries 13.5 s under load 50; a warm lane refresh 10-12 s (receipts); a lane holds 12-68 MiB of its own here. Where the volume cannot clone, a lane holds its full size: there only the soft and hard rules and the maximum of 6 protect the disk.
