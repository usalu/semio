# 🚚️ From `ccx` to the site

Checked by reading and light runs on 2026-12-25; **no step below that compiles, seals, builds a site or opens a browser has been run**. Run from the ticket folder unless a step says otherwise. `T` below is the ticket folder, `ROOT` the root sealed in step 1.

## Before the first step
| Check | Command | State on 2026-12-25 22:25 |
|---|---|---|
| `ccx` compiles (bim-live) | | host library check passes; wasm check of the five roots running (bim-live's report) |
| Laws of `ccx` pass | | **not run yet; they must pass before anything is deployed** (step 5 onwards) |
| Host space | `df -g ~` | 25 GiB free; the build stops below 16 GiB, its image grows by about 5 GB, the kept lane adds under 1 GB (estimate) |
| Build image mounted, at least 3,000 MiB free | `df -m ~/.l/3f08/x/p-16c1dec9/m` | 9,100 MiB |
| Keep | `~/.frz/planb`, `~/.frz/deps`, `~/.l/3f08/c/9ab49d65e78f` (seal base), `~/.frz/site-1223e/deploy` (published, served) | present |

## Steps
### 1. Seal
The seal is the 1223f root plus every difference of `ccx`. Run it again after the last change of `ccx`.
```bash
python3 -I make-ccx-list.py ~/.l/3f08/c/9ab49d65e78f ~/.frz/ccx ~/.frz/overlay-ccx/list.txt
```
On 22:18 it listed 14,826 paths (8,537 changed, 5,972 added, 317 removed), 2 min 10 s, load 10 to 18.
```bash
LIST=$HOME/.frz/overlay-ccx/list.txt FROM=$HOME/.frz/ccx PATCHES=/dev/null sh playground-cycle.sh prepare $HOME/.l/3f08/c/9ab49d65e78f
```
Seals, regenerates styling, republishes the framework members and three locks, then checks membership and source closure. It prints `prepared <ROOT>`. Time and memory: not measured. The crate size gate is part of step 3.

### 2. Nothing lost
```bash
python3 -I feature-loss-check.py ~/.l/3f08/c/9ab49d65e78f ROOT
```
Run against `ccx` today it exits 1 with exactly 11 items, all explained: the nine `cursor*` commands and `🎮️commands/🧭️cursor-keys` (the host's keyboard cursor replaced them), and `📤️export/🧾️json` (now `⚠️diagnostics`). Any other line stops the release.

### 2b. Admission requests fit
The compiler broker reads 65,536 bytes of an admission request and hangs up on more ("broker closed"). `component-local.sh` runs this first and stops; run it after every re-seal:
```bash
python3 -I admission-size-check.py ROOT
```
It sums the artifact paths of each crate's direct dependencies (from the manifests) and refuses over 60,000 bytes. On root `4b72eda49395`: `semio-s-artifact-bim-model` 66,344 (336 dependencies, refused), `…-mut-any-190` 55,804 (284), `…-entities` 29,307 (151). The estimate is about 2 % to 4 % under the reported real request (67,658 in the check lane, about 69,000 in the component lane), so `mut-any-190` is near the edge too.

### 3. Component
The build gets a temporary folder of its own that no collector owns: a lane temporary folder vanished in the middle of a compile (blocker `g1-m15-478`). That the build tool hands `TMPDIR` on to every compiler is not verified.
```bash
mkdir -p ~/.frz/tmp-component
```
```bash
TMPDIR=$HOME/.frz/tmp-component sh component-local.sh ROOT ccx
```
While it runs, look at the capacity gate. When **our** request has waited more than 60 s, move it forward with the key that `repo capacity status` shows for it. Check that the key belongs to our own process id; never cancel another's job.
```bash
repo capacity status
```
```bash
repo scheduler prioritize <key>
```
Produces `~/.frz/bim-component-ccx/` (wasm, `channel-version` = 27, `root/` with the descriptor), `~/.frz/bim-lane-ccx.tar.gz` and `🗑️generated/components-N.log` with `components-N.calls/`.
Read the `[collect]` lines: the descriptor's "written" time must be of this build (the describe step writes it into the live tree; 1223e's and 1223f's are identical), and `lane kept` must not say `MISSING`.
Time: 1223f took 83 min (measured, smaller tree); expect more. Peak memory: not measured for BIM; the capacity broker admits each unit.

**If a crate is refused or killed for memory (fallback only, first thing to try):** compile that one crate with `-Zno-parallel-backend`. Energy measured 10.4 to 7.5 GB on its largest crate and 3.4 to 2.9 GB on its hub crate, same result, more time. Not part of the planned build: it changes the unit keys, and 1223f was built without it. Energy passes it in its own runner (`link/crates.py`, `LARGE`); how to give it to a single crate through our build is not worked out or tried.

### 4. Site
```bash
SNAPSHOT=ROOT FRAMEWORK_ROOT=$HOME/.frz/ccx SITE_NAME=site-ccx sh site/source.sh
```
About 10 min (`site/README.md`). `SITE_PATCHES` stays empty: `ccx` has the space rule of `space-hint-1223e` and orders line actions itself (`ShellHelpers/🚪️engagement-line-order`), so `line-turns-1223e` does not apply and is not needed (by reading).
```bash
sh site/rest.sh $HOME/.frz/site-ccx/src ROOT
```
```bash
TREES="🧰️framework" sh site/rest.sh $HOME/.frz/site-ccx/src ROOT
```
```bash
DESCRIPTOR_ROOT=$HOME/.frz/bim-component-ccx/root repo capacity run --memory=900 -- sh site/component.sh $HOME/.frz/site-ccx/src $HOME/.frz/bim-component-ccx/semio_hub_bim_component.wasm
```
Channel check, transpile, descriptor check, recovery blocks, **function merge** (law, merge, validation; 1.4 s and 0.75 GB measured on 1223f), assets, Vite build (about 3.4 GB for a minute, `site/README.md`), `finish.mjs`. Result: `~/.frz/site-ccx/deploy` and `merge-map.tsv`. Total on 1223f: not timed.

### 5. Acceptance
```bash
python3 -m http.server 6340 --bind 127.0.0.1 --directory "$HOME/.frz/site-ccx/deploy"
```
From the repository root:
```bash
FIRST=$HOME/.frz/deploy-test/first SECOND=$HOME/.frz/site-ccx/deploy sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/site/accept-ccx.sh" http://127.0.0.1:6340 "$HOME/.frz/accept-ccx"
```
`FIRST` is the version that is online (`~/.frz/deploy-test/first`). The upgrade from the version served on port 6332 (`site-1223e/deploy`) has to pass too, in both languages:
```bash
bun ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/site/upgrade.mjs" "$HOME/.frz/site-1223e/deploy" "$HOME/.frz/site-ccx/deploy" "$HOME/.frz/accept-ccx/upgrade-6332-en" en
```
```bash
bun ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/site/upgrade.mjs" "$HOME/.frz/site-1223e/deploy" "$HOME/.frz/site-ccx/deploy" "$HOME/.frz/accept-ccx/upgrade-6332-de" de
```
`GROUP=gate` first decides whether it may go to the user. Needs installed Chrome. Time and memory: not measured.

### 6. Measurement
From the repository root, on a quiet machine:
```bash
repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/browser-acceptance/ccx-measure.ts" --url http://127.0.0.1:6340 --component ccx
```
Writes `ccx-measurement-<time>.md` against the 1223e numbers. State the load with them.

## Changed for this run
| File | Change |
|---|---|
| `planb/module.mjs` | **Would have stopped step 4:** the transpiler binary and the two receipt files it reads from the live build cache are gone there. It now falls back to `~/.frz/planb`. |
| `component-collect.py` | copies the descriptor into `bim-component-NAME/root` (was done by hand) and keeps the lane for relinks |
| `record-calls.py` (new), `snapshot-build.sh` | records the compiler and linker calls of the component crate during the build |
| `component-local.sh` | no unpacked second copy of the libraries (`SYMBOLS_GIB=0`; was 1.8 GB) |
| `make-ccx-list.py` (new) | the list for the seal |
| `relink.py`, `relink-one-crate.md` (new) | replacing one framework crate later |

Laws that pass: `component-collect-test.py`, `record-calls-test.py`, `relink-test.py`. The recorder and the lane archive have not seen a real build.

## Kept lane: size
Not measurable for BIM before the build. Energy's lane holds 2,276 archives: 13.2 GiB `.rlib` and 1.8 GiB `.rmeta` apparent (7.9 GiB by `du`, which counts shared blocks once). BIM's 778 own archives of 1223f packed from 1.77 GB to 166 MB; so the packed lane is expected below 1 GB. `component-collect.py` does not pack it below 18 GiB free.

## Old copies that can go (nothing deleted yet)
Free on the host now: 30 GiB (25 GiB at 22:12). With about 5 GB for the image and under 1 GB for the lane, the build stays above 16 GiB **without deleting anything**.
Sizes are what APFS would free for the entry alone (private size of its files, GiB). Blocks shared between clones are not in them, so a whole family deleted together can free more.

### Ours, not needed
| Path | GiB | Why nobody needs it |
|---|---|---|
| `~/.frz/backup-1223/bim-1223e-before-splits` | 0.89 | state of `bim-1223e` before its crate splits; 1223e was compiled and published since |
| `~/.frz/backup-1223/ccx-20261224-{1412,1420,1502}.tar.gz` | 0.13 | superseded by `ccx-20261224-2036.tar.gz` (kept) |
| `~/.frz/backup-1223/ccy-20261224-{1527,1549}.tar.gz` | 0.09 | superseded by `ccy-20261224-1616.tar.gz` (kept) |
| `~/.frz/bim-merge/{core-*.wasm,core-*.gz,merge-map.tsv}` | 0.25 | measurement copies, made again in seconds from the 1223f component; keep the `merge-functions` binary |
| `~/.frz/bim-component-1223c`, `bim-component-1223e` | 0.40 | superseded by the published 1223f (kept); 1223e's descriptor is identical to 1223f's |
| `~/.frz/bim-symbols-1223e.tar.gz` | 0.15 | names for 1223e traces; its measured baseline is stored as `ccx-1223e.json` |
| **Sum** | **1.9** | |

### Probably ours; confirm the owner first
| Path | GiB | What it is |
|---|---|---|
| `~/.l/3f08/c/.t7524-4e443cd0` | 0.85 | half-made snapshot of 2026-12-23 21:04; process 7524 is gone |
| `~/.l/3f08/c/2ef72166751d` | 1.44 | sealed root of 2026-12-23 20:59, named in neither the BIM nor the energy ticket |
| `~/.frz/site-1223f-merged` | 0.22 | my comparison build; only after bim-browser is done with it |
| `~/.l/3f08/c/ab8fd3a47a13` | 0.05 | 1223e's source; named by two energy scripts, so ask energy |

### Leave
`bim-1223e`, `bim-1223f`, `ccy-*`, `round5-keep`: alone they free next to nothing (all blocks shared). `backup-1223/bim-goal` is being written now (a change guard). `site-1223e` is served. `deploy-test` holds the version that is online and is needed by the upgrade test. `9ab49d65e78f` is the seal base. The other sealed roots of 2026-12-24 free about 0.05 GiB each and some are energy's. `energy-*`, `planb`, `deps`, the newest `ccx`/`ccy` backups, `832e6e059eef` and `a140e7f0472d`: untouched as told (energy's lane and link folder alone are about 25 GiB, if energy no longer needs them).

## Run log
- 2026-12-25 23:30 to 23:33: list and seal of `ccx` (before the wasm check ended): root `~/.l/3f08/c/4b72eda49395`, 14,812 files changed against 1223f, locks clean.
- Step 1 stops at membership with 7 missing workspace members (norm, energy, puzzle, block). None is among the 1,111 packages of the component (checked from the manifests). `source-closure-check.ts` was then run by hand: 1,197 packages, 0 failures. Follow-up: add the 7 members to those workspaces in `ccx`.
- Feature loss against 1223f: 9 items, the `cursor*` commands only (both folders reported earlier are present).
- In the root: `with_native_receiving_exact` at supersession 46, replay 42 and pack 42, no `_quoted` left in those three; the 16 camera-projection and surface-pick files equal `ccx`. `framework/Cargo.toml` and `Cargo.lock` differ from `ccx` by the seal's own republication.
- Waiting: bim-live's wasm check. After it: list and seal again, then step 3 with `python3 -I watch-build.py <pid of component-local.sh> "$PWD/🗑️generated/components-*.log" 🗑️generated/watch-build.log` beside it.
