# Peak memory of `repo cargo check` (2026-12-24)

Status: stopped on the user's instruction before the measurements were complete. No value is proposed and no stage was built.

## Question

`cargo check` declares `memoryMegabytes` 6144 for the fleet (`⚙️operations/🔣️catalog.json`). A 16 GB worker with 4 to 9 GB free and a 3.3 GB floor has 0.7 to 5.7 GB of room (`decideRemoteExecutionNeedV1`: room = available - floor), so it takes such a check only when more than about 9.4 GB are free.

## Method

`cargo-check-peak-sampler-2026-12-24.py <workspace> cold|prime|warm <out>` runs `repo cargo --store=shared --configuration=prototype --offload=never -- check --keep-going --locked --lib --bins --tests --manifest-path <workspace>/Cargo.toml` and sums `phys_footprint` over the process tree every 0.1 s or so. `cold` adds `--fresh-lane` and `SEMIO_UNIT_CACHE=off`; `prime` and `warm` use the shared lane with the unit cache on. Host: 32 GB, 10 cores, shared with other work. Grant = what the `cargo` capacity grant reserved.

## Peaks

| Workspace (lock packages) | Run | Exit | Peak MB | Largest rustc MB | Jobs | Grant MB | Seconds |
|---|---|---|---|---|---|---|---|
| stdio part21 oracle (3) | cold | 0 | 232 | 85 | 2 | 3594 | 129 |
| stdio part21 oracle (3) | prime | no result | - | - | - | - | - |
| stdio part21 oracle (3) | warm | 0 | 185 | 18 | 1 | 2044 | 301 |
| stdio pptx oracle (71) | cold | 101 | 466 | 280 | 1 | 2014 | 270 |
| stdio pptx oracle (71) | prime | 101 | 233 | 47 | 1 | 2014 | 264 |
| stdio pptx oracle (71) | warm | 101 | 306 | 56 | 2 | 3534 | 229 |
| stdio wav artifact (613) | cold | stopped, incomplete | - | - | - | - | - |
| norm en1993 (1109) | - | not run | - | - | - | - | - |
| hub (5147, 367 members) | - | not run | - | - | - | - | - |

- pptx exits 101 on a real compile error (E0716 in `semio-s-artifact-stdio-pptx-test-oracle`, lib); its peaks cover what compiled with `--keep-going`.
- Seconds include waiting for capacity.
- The three small results say nothing about the large workspaces. They do not justify a new fleet value.

## Parallelism and the grant

The grant was 1 or 2 of 10 jobs on this busy host, with a compiler broker budget of about 2.0 GiB per job; `CARGO_BUILD_JOBS` equalled the granted jobs. One log shows job tokens growing later from 1 to 6 and 7 of 10 as cores became free, so the initial grant is not an upper bound on concurrent compilers. Sizing: fixed 1536 MB (`operations.cargo`), check unit 640 MB (`subcommandUnitMegabytes.check`).

## Does the supervisor end a run that exceeds its grant?

No, not for the excess alone.

- Controlled run: `repo capacity run --memory=256` around a program holding 1500 MB for 45 s, about 8.5 GB available: it survived and exited 0.
- Pure warden probe `cargo-check-grant-supervisor-2026-12-24.test.ts` (3 pass), one 9000 MB run on a 2048 MB grant on 16 GB: calm host, no action; guard (2800 MB available, pressure warn), no action; danger (900 MB, critical), cancel with reason `danger`. The probe has one subject only and no within-grant control, so it does not show how the excess ranks victims.
- Code: `decideHostWardenV1` counts excess over a grant only when the host is not spare. The job-limit watchdog (`runLimitedJobV1`) is used by the `scheduler` command, not by this cargo ingress. The remote worker's meter records task peaks; I saw no limit enforced there, but did not read every path.

So a lower declared value is not enforced as a ceiling: an underestimate costs memory on the worker until the warden acts under pressure.

## Side findings

- `repo cargo check <workspace>` without switches passes `--lib --bins --tests`; on a workspace with no library target it fails with `no library targets found` (seen on the stdio bmp codec generator).
- Parked `repo land` processes waiting for a landing window match `pgrep -f "repo [l]and [/.]"`, which delayed measurements by more than 30 minutes.
- The sampler first read a `repo capacity status` answer of `report budget reached` as 0 MB and aborted the part21 prime run three times. Fixed in the script; the fixed version has not completed a run.

## Stage

`~/.local/share/semio/cargo-check-floor-stage/` does not exist. Nothing was handed over, no live source file was edited, no test pins a value.

## Next

Run wav, en1993 and hub (cold and warm), then set `cargo check` `memoryMegabytes` from the largest peak plus margin, or bound jobs if the large workspaces need it.
