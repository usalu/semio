# Release build and hosted acceptance: plan in execution order (23 December, about 05:20)

Read only: nothing was built. Command of the goal:

```
repo --tool=semio --workers=off run @semio-tech/semio-tech-play:accept-release-norms --configuration=release --parallel=1
```

## Release phase, state 16:00 (read only; supersedes the order and disk sections below)

**Blocked today in live, not in `~/norm-frozen`:** an unfinished split from another machine (since 15:24) leaves the framework unresolvable: no manifest for `🎟️original-actor-context`, no `🔺️face-triangulation/🦀️.rs` (mesh-engine), no `📇️head-seeding/🦀️.rs` (store history). Seven test fixtures are missing too. `held-breaks.py` watches this every 30 minutes. Hosted pilot and release both wait for it.

### What the hosted acceptance needs

| Need | State now | Size | Time (measured earlier) |
|---|---|---|---|
| live tree that resolves | **no** (above) | | other machine |
| free disk | 29 GiB | **41 to 45 GiB**: peak 17 to 21 above the 24 GiB reserve | |
| release engines `surface-wasm`, `editor-wasm`, `graph-wasm` (no puzzle, no flow in scope `norm`) | built 20/21 December, stale | booked 3,000 / 2,048 / 2,048 MB in the pilot; output 2.8 to 6.4 MB each | not measured |
| release jobs `describe-tool`, `fonts`, `font-assets` | never finished here | font tool books 2,304 MB (row is in live) | not measured |
| five norm components (`wasm32-wasip2`) | none on this machine | 1,925 units, about 4.2 GiB; linked forms up to 5 GiB | scope of 3,061 units: 1 to 5 h for everything, 36 min to 3.2 h of it compile |
| five descriptors re-described (`release-redescribe.ts`) | stale | | part of the line above |
| compaction of `.cache/b/d` (image 21 GiB, 15 used) | offline, nothing may run | gains about 6 GiB | not measured |
| patches `release-scope.patch` (13 files), `release-job-graph-font-assets.patch` (3) | both apply to live and to frozen; `font-tool-booking.patch` is already live | | minutes |

### Live or `~/norm-frozen`

- `~/norm-frozen` (taken 14:40, before the split) has sources and locks but **no `node_modules` and no `.cache`**. Every TypeScript-driven step (component passes, engine `wasm` scripts, font assets, describe, the acceptance) cannot run there. The acceptance must run from live.
- Only plain `repo cargo --manifest-path ~/norm-frozen/...` can use it, as the norm runs do. That could compile units in advance into the shared store. **Not recommended:** the split changes `guest-contract`, which every component depends on, so much would be compiled again; keys for release `wasm32` across the two trees are not proven; a release lane cannot be afforded beside the norm runs.

### Disk

| Step | GiB | Condition |
|---|---|---|
| free now | 29 | |
| retire lane and unit store `p871e8` | about 9.5 | after the last norm run; owner word (today nothing may retire it) |
| compact `.cache/b/d` | about 6 | offline, in a pause |
| remove `~/norm-frozen` | about 3.9 | after the last norm run |
| total | about 48 | APFS clones can make the gain smaller: read `df` after each step |

Without retiring `p871e8` it is about 39: **not enough**. `.cache/f` (8.1 GiB) stays.

### Order

1. The split is complete: `held-breaks.py` shows nothing missing beyond the known list; `metadata --offline --locked` passes for root and Hub.
2. Norm runs ended, no norm session writing.
3. Disk steps above; `df` at least 45 GiB.
4. Apply `release-scope.patch` and `release-job-graph-font-assets.patch`.
5. One job at a time: engines and release jobs, then re-describe the five, then `accept-release-norm-scope`.

A scoped acceptance cannot feed hosting (`release-scope-2026-12-23.md`). Publishing still needs the full 75 descriptors (full scope: 6,335 units, 2 to 8 h).

### Possible while the test runs go on

- Done: patch apply checks (live and frozen).
- Light, after the split: Hub and root lock check, `check-descriptors`, `release-plan-probe.py` (offline, no compile), `repo fleet status --section=hosts`, static route tests (booked).
- Not beside the runs: engine builds, component passes, graph planning, compaction.
- Prototype hosted pilot (`hosted-pilot-shared-steps.sh`, `hosted-pilot-engine-steps.sh`) fits the disk (needs 17 GiB) but takes 1 to 3 GB per step out of the norm queue: only on your word.

## Verdict

**It fails today, within its first step, and it does not fit on this disk.** Smallest scope, measured disk basis and time ranges: follow-up sections A to E below, which replace the first estimates.

- 75 of 76 committed component descriptors are stale (channel 25, host 26). The first prerequisite refuses, and the generated registry is empty.
- Free disk is about 32 GiB. The live lane floor is 17.5 % (40,907 MiB), so no new lane can be born at all. Deleting the prototype folder (9.3 GiB) gives about 41 GiB, which leaves almost nothing above the floor.

## What it builds

`build` (release jobs, 28 Cargo passes), then `verify`, then the browser routes against the published pages. The routes are tests, not a build.

| Part | Content | Distinct Rust units |
|---|---|---|
| 28 component passes (`wasm32-wasip2`) | 73 components: 46 in the Hub workspace, 27 in 27 small workspaces | 4,439 (19 passes: Hub 4,371, the 18 others add 68). 9 passes not resolved offline, not counted |
| release jobs | `describe-tool` 618, `fonts` 871 (host); `graph-wasm` 845, `puzzle-wasm` 1,587, `surface-wasm` 372, `editor-wasm` 321 (`wasm32-unknown-unknown`); `font-assets` 2 | 2,138, of them 242 shared with the passes |
| not counted | `native-transpile` (lock needs a download), 9 passes, `flow-wasm`, Vite bundle, map tiles, Stdio catalog | |
| total | | **6,335** |

Plus per component: link, transpile, `wasm-opt` or strip, module probe, publication (73 times), and graph planning before anything.

Source of the counts: `release-plan-probe.py` (locked, offline Cargo metadata and unit graph; no compile).

**Build folders:** release compiler lanes (`.cache/b/r/m/u/l/<id>`, backed by `.cache/b/r/s/<id>/fixed.dmg`), the unit store `.cache/b/r/m/u`, outputs in `.cache/b/p/m/browser/release/`, and a source snapshot.

**Memory** (records, none measured today; table in `hosted-acceptance-plan-2026-12-22.md`): Eurocode component link up to 7.7 GiB (needs about 10.2 GB available, more than sampled with agents running), transpile 5.2 GB, `-Oz` 4.9 GB, graph planning 4.5 to 5.3 GB. It needs a quiet Mac.

**Disk (first estimate, replaced by section C):** Units alone: 6 GiB (1 MB each, as the host release units on record) to 35 GiB (5.5 MB each, as today's debug test lane). Linked cores of 126 to 290 MiB were recorded per large component; for 73 components add 5 to 20 GiB. **Plan for 20 to 50 GiB above the floor.**

**Does it fit beside p871e8?** No. Without it, under today's floor, also no. It needs all of: the prototype folder gone, `lane-wait-lends` and `one-floor-fit-down` applied (floor 22.8 GiB; about 19 GiB then usable), and more space, or the estimate turning out near its low end.

## Which inputs fail today

| Input | State | How it was checked |
|---|---|---|
| Descriptors | **fails**: 75 of 76 stale | `channel-version check-descriptors`, run `20261223T040056385Z-48955-reaah0` |
| Generated registry | **fails**: `plugins` is `[]`, 75 `stale-channel` diagnostics; `playRuntimeComponentIds()` throws `Unknown runtime component cad` | files in `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`; function called in bun |
| Committed pair against built bytes | unknown, likely stale: release `describe` runs in `verify` mode and refuses any difference; schemas changed all day | read of `componentClosureRunV1` |
| Hub lock, root lock | pass | `cargo metadata --locked --offline` |
| `🧰️framework` lock (surface, editor, font assets), native-transpile lock | do not pass `--locked`; native-transpile also needs a download | same |
| 27 extension and composition locks | do not pass `--locked`; 18 resolve offline, 9 need a download (`objc2` among them) | same, with `--lockfile-path` on a copy; live locks untouched |
| (locks, note) | the release snapshot reconciles locks itself (`componentSnapshotLockSettlementV1`); not verified that it succeeds here, so a risk, not a certain failure | |
| NDP registry tables | pass (4,073 entries) | codegen `--check` |
| Feature switches | resolve for the resolved passes. Release `wasm32` units carry `testkit` (job and ephemeral-store crates, one FEM model) and `mutation-testing` (`semio-os-command`, `-kernel`, `-spr`). Who enables them was not traced; an owner should confirm they belong in a release | unit graph |
| 15 routes, static part | pass: `features.ts` 8 pass, 15 skipped; `🟦️.ts` 35 pass, 78 skipped | `bun test`, booked |
| 15 routes, served part | never run in a browser | |
| Norms compile for `wasm32` | **not checked**: today's norm runs are host builds | would need a build |
| Chromium | installed (`chromium-1248`) | folder |

A green route run proves less than "end to end": only ISO 16757 asserts open, edit, infer, export and undo (`hosted-acceptance-plan-2026-12-22.md`, section 3).

Scoped acceptance, corrected command form and current disk sequence: `release-scope-2026-12-23.md` (supersedes the argument form in B and the expected 46 GiB in C).

## Follow-up (05:30): smallest scope, descriptors, disk, advance compiling, time

### A. Smallest scope

The 15 routes load **5 components**, not 76: `norm` (din4108, din16798, iso16757, vdi3805), `norm-energy` (din18599), `norm-eurocode` (1990, 1991, 1997, 1998), `norm-eurocode-materials` (1995, 1996, 1999), `norm-eurocode-structural` (1992, 1993, 1994). None declares `dependsOn` or `consumes`, so the runtime closure is these five (computed with `runtimeComponentClosure` over the source rows; descriptor `contributes` could not be read, being stale, and matters only to a consumer).

| Units (distinct) | Count |
|---|---|
| five components together | 1,925 |
| common to all five | 770 |
| beyond common: norm 172, norm-energy 46, norm-eurocode 373, materials 221, structural 348 | |
| release jobs (without `native-transpile`, `flow-wasm`, bundle, tiles) | 2,138, of them 230 shared with the five |
| smallest scope with puzzle | **3,833** (full scope 6,335) |
| smallest scope without `puzzle-wasm` | **3,061** |

The unit keys do not depend on the `-p` selection: the union of the five single graphs equals the graph of all five (1,925). Building in portions costs no duplicate work.

**Can the target be limited without weakening the check? Not as it is.** `build` uses every pane's closure and takes no scope; `accept-release-norms` depends on all 28 passes; and `verify` renders the **whole** catalog and refuses any stale descriptor. A limited target needs a patch: a new pass for the five, `build` with the closure of scope `standards` (the Vite build already reads `SEMIO_TECH_PLAY_SCOPE`), no puzzle and flow engines. The route check itself is unchanged by that. What gets weaker is `verify`: it would no longer prove the other 71 descriptors and modules current. That is a property of the Play release, not of the Norm routes; whether the Norm acceptance may drop it is the owner's decision. If `verify` stays whole, all 75 descriptors must be re-described and the saving is small. Not written as a patch; page publication with a scope was not read through.

### B. Descriptors

Script `release-redescribe.ts` (dry run by default, `--go` applies, refuses below 45 GiB free): describe, then the channel gate, then `generate`; each step with its input in the output. Argument form of step 1 read from source, not tried. A subset (`bun release-redescribe.ts norm norm-energy ...`) writes its pairs, but the gate stays red while any other pair is stale.

**Can one component be described today from an existing artefact? No.** This Mac has no component `.wasm` of any Norm component (release or prototype) and no built `semio-plugin-describe`; only the three release engine packages exist. The cheapest one-component proof needs a build: `norm-energy` (816 units), through the release pass in `verify` mode, which writes nothing and is expected to refuse with the difference:
`repo run @semio-tech/norm-energy-plugin:component-pass --configuration=release` (not tried).

### C. Disk, measured basis

Source: compiler telemetry, mainly `~/.l/3f08/x/p-16c1dec9/m/components/build-telemetry/units.jsonl` (575 `wasm32-unknown-unknown` release units, 683 `wasm32-wasip2` units of which the newest records are **prototype** profile). This corrects the statement above that no `wasm32` unit is on record.

| | wasm32 units with a record | mean output per unit | total output |
|---|---|---|---|
| five components | 683 of 1,690 | 2.4 MB | 4.2 GiB |
| jobs beyond them | 785 of 1,366 | 2.0 MB | 4.0 GiB |

Units without a record are counted at the mean. Largest units: two input decoder crates, 115 MB each. Highest rustc peak: 1.8 GiB. Release engine outputs on disk: 2.8, 3.7 and 6.4 MB.

**Peak of the smallest scope:** units 8.2 GiB (kept once in the unit store, and once more in the lane unless cloned) plus five linked cores of up to 0.3 GiB each with their stripped and transpiled forms (up to 5 GiB, from ticket records, not measured). **17 to 21 GiB above the floor**; in portions (jobs first, then one component at a time, dropping the lane between them) nearer 17.

| | must be free |
|---|---|
| today's floor 40.9 GiB | 58 to 62 GiB: not reachable |
| floor 22.8 GiB (`lane-wait-lends`, `one-floor-fit-down`) | **40 to 44 GiB** |

Free now: 32 GiB. p871e8 (9.4 GiB) plus compacting `.cache/b/d` (21 GiB image, 15.5 used: about 5 GiB) gives about 46. So: the two pause patches, both of these, and no norm lane beside it.

### D. Fleet and compiling in advance

- **Toolchain:** of 14 workers in the last snapshot, 14 advertise target `wasm32-wasip2`, 13 `wasm32-unknown-unknown`, 13 `wasm-opt`, 14 `node`, all with one toolchain. `wasm32` library units are offloadable; linked ones need the linker identity, which the workers advertise. No `wasm32` offload is on record here, so this is capability, not proof.
- **Unchanged by group B** (`build-pause-rehearsal-2026-12-23.md`; a unit counts as changed if it or a dependency is a Norm crate, `plugin-reactor-core` or `plugin-testing-caller`): 2,233 of 3,833 units, about 4.7 GiB. Jobs: `describe-tool`, `fonts`, `surface-wasm`, `editor-wasm`, `graph-wasm`, `font-assets` **completely**, `puzzle-wasm` 1,129 of 1,587 nodes. Five components: only 783 of 1,925. The `arena` step after the pause would change most of the framework and void this.
- **What could run in advance:** exactly the job commands of the unchanged release jobs (same command, same keys), not a `-p` selection of framework crates (other features, other keys).
- **Not now.** Disk is below the floor, so no new lane is born; the outputs would take about 4 GiB that norm runs need; and the `🧰️framework` lock does not pass `--locked`, so building surface or editor would rewrite a shared file. Start it right after the disk is freed, one job at a time, `SEMIO_OFFLOAD=distribute`.

### E. Time

| scope | range for compile plus five or 73 components | basis |
|---|---|---|
| smallest (3,061 to 3,833 units) | **1 to 5 h** | low: the recorded unit times add up to 2.4 h one at a time, 36 min at four in parallel; high: 3.2 h at today's fleet rate of 20 units per minute, plus the 88 min an older held release took to reach its final link |
| full (6,335 units) | **2 to 8 h** | same two rates (4 h serial sum scaled per unit, divided by four; 5.3 h at fleet rate) plus the same allowance, more for 73 local link and transpile stages |

Weak points of both: records are partly prototype profile, link/transpile/strip of the Norm components is unmeasured, graph planning (over 66 min once, never finished) is not included for the acceptance command. `describe` avoids that planning only for step 3.

## Order of execution

`T` = this ticket folder, `NDP` = `✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp`, from the repository root.

### 0. Before

All norm sessions ended, no schema or registry change pending, build pause applied (`bun build-pause.ts`). Its schema steps make descriptors stale again, so step 3 comes after it.

### 1. Disk (owner decision)

Delete the prototype folder of p871e8 once no norm run needs it (cost: about 50 min for the next norm on a new lane). Then `repo cache gc --idle`. Check `df`: at least 45 GiB free before step 3, and watch it.

### 2. Cheap checks, minutes, no build

```
repo run @semio-tech/framework-os-dev:channel-version-descriptors-check
python3 -I "$T/release-plan-probe.py" "$T/🗑️generated/release-units.json"
/usr/bin/python3 -I -B "$NDP/🏭️codegen/🐍️.py" "$NDP/🔣️.json" "$NDP/🗃️table.rs" --check
ROUTES="./✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests"
bun test "$ROUTES/🟦️features.ts" && bun test "$ROUTES/🟦️.ts"
repo fleet status --section=hosts
```

Then one early compile proof, the cheapest way to find a `wasm32` error before hours are spent (a build, not tried): `repo cargo --configuration=release -- check --manifest-path 🌎️hub/Cargo.toml --target wasm32-wasip2 -p semio-hub-norm-component`, and the same for the four other Norm component packages.

### 3. Regenerate the descriptors (this is the main compile)

```
repo run workspace:components --configuration=release -- describe --all --profile release
repo run @semio-tech/s-dev-composition:generate
```

The exact argument form is read from source, not tried. It builds every component from release bytes in one driver run, writes the differing pairs and needs no planning of the acceptance graph. Expected afterwards: check-descriptors reports 0 stale, diagnostics `[]`.

A text edit 25 to 26, as used for 24 to 25, is **not** enough: each descriptor has a `.semio` pack twin, and release `describe` compares the whole pair.

### 4. Lock repairs

Only those the snapshot does not settle. By the owner of each workspace, through `repo cargo`; the 10 that download need network.

### 5. Acceptance

The command at the top. After a browser failure, rerun single routes with `NORM_ROUTE_IDS` through `repo run @semio-tech/semio-tech-play:test-release-norm-routes` (that the variable reaches the task is not tried). Graph planning is the open risk: in run 12 it had not finished after 66 min (slice worker above 3.4 GB).

### 6. Time-budget tests that debug runs skip

Host release builds: they share **no** units with the component passes (other target), only build scripts and proc macros where features agree. They can run before or after; after is better, because disk and memory go to the release first. They share units among themselves: run them one after another into one lane.

One command shape for all 15, with one filter list for every norm (libtest ORs the filters):

```
find "$PWD/✏️s/🔌️plugins/📕️norm/🗿️artifacts" -mindepth 1 -maxdepth 1 -type d ! -name '*handcrafted-rows' | while read -r dir; do
  n=$(basename "$dir" | grep -o '[a-z]*[0-9]*$')
  repo capacity run --memory=4400 --cpu=4 -- repo cargo --store=shared --configuration=release --parallelism=1 --language=en -- \
    test --release --locked --no-fail-fast --manifest-path "$dir/Cargo.toml" \
    -p "semio-s-artifact-norm-$n" -p "semio-s-artifact-norm-$n-editor" -p "semio-s-artifact-norm-$n-scene" \
    -- latency_bench stays_interactive within_the_budget hold_the_live_budget within_the_commit_budget within_the_cold_budget
done
```

No `--ignored` is needed: the ignore applies only with debug assertions. Count per norm that the expected tests ran; a filter that matches nothing also exits 0. Expected: 14 editor benches (all but ISO 16757); scene gates in EN 1990, EN 1991, EN 1993, EN 1995, EN 1996, EN 1999, DIN 4108, DIN 16798 and ISO 16757; two compliance gates in EN 1990; the remedy gate in EN 1992. **The table in the pause order lacks EN 1996 and EN 1997.** The command is not tried; `--locked` may need the lock fit that `norm-frozen-build.sh` does.

## Fleet and time

- **Offloadable:** `rustc` units (library and proc-macro compiles) and the stages transpile, `wasm-opt`, module probe. **Local:** build-script runs, metadata strip, bundle, publication, graph planning; final links unless a worker has the matching linker.
- **In advance:** step 3 is the precompile: it fills the unit store that step 5 reads. Whether the keys match across the two source snapshots is **not proven**; proc macro identity can invalidate everything downstream (`proc-macro-identity-2026-12-23.md`), so run `proc-macro-double-build.ts` first. The server keeps a blob for a median of 20 min, so plan on the local store only.
- **Time:** see section E above; do not schedule the run without a resume point.
- One run at a time, offload left on (`SEMIO_OFFLOAD` default), nothing else heavy on this Mac.

## Dry check, 23 December, about 10:10

Method: `bun build-pause.ts --shadow=<scratch> --keep` (rehearsal of groups A and B in a scratch copy), then `git apply` of the two release patches on the files of that copy, or of the live tree where no step touches them. No build, no cargo run.

- `release-job-graph-font-assets.patch` (3 files) and `release-scope.patch` (13 files) both apply. No step of A or B touches their files.
- The new table crates `…-ndp-vdi3805` and `…-ndp-iso16757` are dependencies of the NDP registry crate, so they are in all five components of the scope. Both are in `📋️build-owners.json` and in `🌎️hub/Cargo.lock` of the patched copy (live: not yet). `--locked` was not run against it.
- Disk estimate unchanged: two small data crates among 1,925 units. The registry now has 4,962 rows, not 4,073.
- Three pause steps did not rehearse (`queue-fields`, `ordering`, `red-fixes`): a foreign change to the broker in live at 09:48. a78 is re-cutting them. They do not touch release files.

## Where 40 to 44 GiB come from

Free now: 19 GiB. Nothing was deleted. Sizes are `du`; APFS clones can make the real gain smaller, so read `df` after each step.

| What | GiB | Still needed by | May go |
|---|---|---|---|
| lane `p871e8` (`.cache/b/r/s/p871e8`) | 9.3 | the remaining norm runs, EN 1995 large last | after the last norm run |
| compaction of `.cache/b/d` (image 17 on disk, 10 used) | about 7 | a78, inside the pause | in the pause |
| `~/norm-frozen` | 4.5 | the norm runs | after the last norm run |
| `~/typecheck-a` | 3.9 | a78 until the re-check of group A | after it |
| rehearsal copies `$TMPDIR/build-pause-*` (135 folders) | 3.0 | a78's dry-run watcher uses the newest | when the pause is applied |
| this session's scratch: `wardenfix` 2.5, `lcf` 0.9 (not mine), mine about 0.4 | about 3.8 | owners to confirm | after confirmation |
| scratch of ten other sessions under `/private/tmp/claude-501/s` | about 3.7 | unknown, not ours | only by their owners |

The first four rows give about 25 GiB, so about 44 GiB free: enough for the 40 to 44 needed, below the 46 to reckon with. The rehearsal copies and the session scratch add about 7 GiB (about 51). Free space went from 21 to 19 GiB between 09:49 and 10:10, so read `df` again before starting.

Not on the list: `~/.l/3f08` (`p-16c1dec9` 8.0 stays, the code copies 4.6 are to be left, the snapshots are clones), `~/semio-rescue` 1.7 (not mine, purpose unknown), `.cache/f` 8.1 (run records, under the ledger's budget), the four `~/norm-frozen-backup-*` (under 1 MB together: nothing to gain).

## Fonts, plugin-web support, engines (23 December, about 11:10)

Read only; nothing was built or applied.

### What the 4,736 MB are

A booking estimate, **not a measured peak**: no run of the font tool has ever finished here, so the estimate store (`~/Library/Caches/semio/host-capacity/estimates.json`) holds no sample of its class `run:build:semio-framework-canvas-font-assets:build`.

- Rule: operation `run` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json` (`fixedMegabytes` 1536, `forecast: true`). A forecast run starts with a quiet grant (640 MB) and grows into the full request when work has to run. The run printed "sized at 84% of the default from 6 earlier run(s) of its class". 84 % of 1536 + 4096 = 4,731 fits 4,736; this decomposition is my inference from the numbers, not read in the code.
- The tool itself is 21 lines (`🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/🦀️.rs`): it writes the fonts that the crate `typst-assets` embeds into one file. Its memory is that of compiling two crates; working font by font or with a pool would not change the booking.
- Patch `font-tool-booking.patch` (one row in `classCeilings`, **not applied, not tested**, `git apply --check` passes): declares 2,304 MB for this target, which by `hostClassBoundV1` caps the booking at less than half. 2,304 is chosen, not measured. After one finished run the store holds the real peak; keep or drop the row then.

### Why the graph took so long

Run `20261223T090414377Z-36971-uasd4r`: `repo run` reads the graph from a source snapshot. For this snapshot nothing was reusable ("0 restored owner checkpoints, 0 memoized"), so all 61 owners were read; with waits for capacity the graph was published after about 46 minutes, then the run waited about 8 minutes for the scheduler, then for the growth. The target does not ask for a fresh graph; a changed tree gives a new snapshot digest and the graph is derived for it. Whether unchanged owners are restored after a small change was not observed.

- `--graph-policy=current` exists only for queries (`repo graph`, `repo show`), not for `repo run`.
- A direct start of the package script is refused ("Original parent Script process invocation required"), so there is no command that skips the graph.
- What helps: run in the build pause, when no file changes, one target after the other, so that the later targets read the graph sealed by the first (expected from the digest keying; not proven).

### Commands, in this order, no norm run beside them

From the repository root, `T` = this ticket folder. Check `df -g .` before each: at least 17 GiB free. The font tool may book 4,736 MB (approved by the coordinator, only with no norm run going), or 2,304 MB with the patch.

```
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 SEMIO_BUILD_MODE=prototype
repo --language=en --workers=off run semio-framework-canvas-font-assets:build
repo --language=en --workers=off run semio-os-infinite:fonts
repo --language=en --workers=off run @semio-tech/framework-plugin-web:support
sh "$T/hosted-pilot-engine-steps.sh"
```

This is the prototype preparation of the hosted pilot (the release build has its own order above). The engine script books 3,000 MB for surface and 2,048 MB for editor and node graph.

## README steps that are still open (23 December)

`D` = `T/readme-drafts`.

1. ISO 16757 and VDI 3805: once their sessions have read `D/iso16757.md` and `D/vdi3805.md`, and no run of that norm is syncing, copy each to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<folder>/README.md`.
2. EN 1998: once no run of EN 1998 is syncing or running, `(cd "$D" && python3 -I status.py --go en1998)`.
3. Do not run `D/write.py`: it would overwrite the sessions' corrections in the drafts.

## Tools only, checked by reading and queries (17:50)

Nothing was built, applied or collected.

| Item | State | How |
|---|---|---|
| `release-scope.patch` | applies to live | `git apply --check` |
| `release-job-graph-font-assets.patch` | applies to live | `git apply --check` |
| `font-tool-booking.patch` | already live | reverse check passes |
| `accept-release-norms` | all 52 targets of its `dependsOn` closure exist, every `📜️script.ts` is there | read of `📋️project.json` files |
| engine steps, fonts, `font-assets`, `plugin-web:support`, `workspace:components`, `s-dev-composition:generate` | projects, targets and script files exist | same |
| routes | 15 of 15 norms in `🛣️browser-routes/🧫️fixtures/🔣️.json` | read |

### Missing

1. **`diskutil` hangs on this Mac** (since about 17:35): `diskutil image attach --help` does not answer in 30 s. Every `repo show project` ends with `diskutil image attach --help exited with status 1`, and the `repo` MCP backend did not start. A release needs image lanes, so it cannot run like this. Known cure: `sudo killall storagekitd` (owner).
2. **Hand starts of package scripts** (`repo ./📜️script.ts ...`) are refused by live (`Original parent Script process invocation required`, blocker `g1-m04-1`). Fixed in both pilot scripts and in this plan: they start project targets now (`sh -n` passes; not run). One target is new: `@semio-tech/norm-energy-plugin:component-pass` (the one-component proof of section B; it deliberately declares no release pass metadata). `hosted-pilot-en1991-2026-12-22.md` still shows the old hand forms and is a report of that day.
3. **Graph planning does not fit a small booking:** `repo run` under a 900 MB grant is refused at `graph-plan` (needs 2,048 MB; the slice asks for 5,955 MB, minimum 1,148). The release run must be booked at full size, with no norm run beside it.

## `diskutil` and the second batch of the repo tool (18:20)

All of `second-batch-repo-after-storage` (1d039182), `front-door-lazy-progress` (c77dcfc4), `second-batch-types` (5d13ea8e), `adjusted-figure-race` (27fa9d5a) pass `git apply --check` against live. None changes the admission schema or the scheduler manifest, whose digest is the broker protocol (`437500c3daf4`); the digest was not recomputed.

| Path that asks `diskutil` | While `storagekitd` is wedged |
|---|---|
| attach of an image | already in live: probe with a 10 s bound, then `hdiutil` |
| remount of an attached lane volume | the batch (`storage-remount-wedged`): `/sbin/mount` |
| `repo show project`, `repo run` | **not shown to be cured by the batch**: it changes neither the probe nor its runners |

The failing runs end with `diskutil image attach --help exited with status 1 signal null / diskutil: interrupted`.

**Traced once, 17:54** (`repo show project`, 900 MB, no norm run waiting): one `diskutil image attach --help` child of the command process itself, alive 71 s. A stack tracer preloaded through `BUN_OPTIONS` did not reach that child process, so there is no stack. By reading, two places dropped the signal that ends the probe child at 10 s: the attach-slot wrapper treats `image attach --help` as an attach (its own signal replaces the probe's), and the runners of the storage script and of the exec port ignore a call's signal. The child then lives until `diskutil` gives up, and fails inside its caller's runner.

**Patch `storagekit-probe-kill.patch`** (applies to live, alone and on the second batch): an attach asks the probe with the probe's own runner (`SIGKILL` at the bound), never the caller's; the exec runner honours a call's signal. On `wedged` the attach goes through `hdiutil` as before. Tests: a stand-in `diskutil` that never answers is judged wedged and is dead afterwards; an attach never puts the question to its caller's runner; an aborted call kills its child. On a scratch copy the image tests fail the same nine names before and after, plus none. That this ends the failure of `repo show project` is **not proven**: `diskutil` can be asked after the install.

Still missing: the verdict is remembered per process only, so every new command pays up to 10 s while the daemon is wedged.

**Install:** `sh install-b.sh --go` in the window between the small and the large runs (group `c2` of `build-pause.ts`: the second batch and this patch; protocol `437500c3daf4` computed from live 18:40 and checked again after the patches; `sh install-b.sh --back` returns binary and sources). The script was never run; `sh -n` passes and the pause tests pass (25). It runs nine test files and needs them green (one repeat). In a partial scratch copy seven of them pass (43 tests); `remount.test.ts` and `value.test.ts` fail there for want of the repository's Python and `ajv`, so they are **not proven here** (the bundle notes report them passing). Left out: the stranded, attach and reclaim suites, which fail without these patches too. At 18:55 `diskutil` answers again.

## Graph planning: bookings and reuse (18:20, by reading)

| Booking | Value | From |
|---|---|---|
| graph slice asked at admission | 5,955 MB, minimum 1,148 to 1,482 MB | run `20261223T162629576Z-75367-1s4a1t` |
| `graph-plan` under an enclosing grant | at least 2,048 MB | same run, refusal |
| measured peaks of `slice:graph` | up to 6,553 MB | `~/Library/Caches/semio/host-capacity/estimates.json` |
| measured peaks of the graph services | below 1,000 MB | same |

- Never wrap `repo run` in `repo capacity run` with a small grant: the plan is charged to that grant. Start it bare; it admits itself. Free memory for about 6 GB, no norm run beside it.
- **Reuse exists for selected runs:** `loadBuildGraphOnceV1` first reads the newest sealed generation (`readSealedSelectedGraphV1`) and checks it against the owner registry, the source observations and the toolchain; if that holds, nothing is planned. Otherwise it reads the selection's sources anew. So one plan serves later steps only as long as no observed file changes: run the release steps in the frozen window, one after another. Run 12 and the 46 minute read of 23 December are the cold cost.
- Not shown: that one sealed generation covers the targets of all steps (the first `accept-release-norm-scope` closure contains the engine, font and support targets, but the order here starts with the small ones), and no flag was found that makes `repo run` insist on the sealed one (`--graph-policy=current` is for queries).

## Release steps on one graph generation (18:45, not tried)

The scoped acceptance already contains every build step: its `dependsOn` runs the engines, the fonts, `plugin-web:support` and the tools, and the driver compiles the five components. So the release is **two bare `repo run`s**, not a chain of single steps; the pilot scripts are for the prototype build only.

Before, all in this order, then nothing more is edited: build pause and second batch installed; `release-scope.patch` and `release-job-graph-font-assets.patch` applied; locks settled (`metadata --offline --locked` for root, Hub, `🧰️framework`); disk at least 45 GiB; norm runs ended.

1. `bun release-redescribe.ts norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural --go` (`workspace:components ... describe`, then the catalogue `generate`).
2. `repo --workers=off run @semio-tech/semio-tech-play:accept-release-norm-scope --configuration=release --parallel=1`

One generation is certain within step 2. Step 1 writes descriptors and generated catalogue files; if any of them is an observed source, step 2 plans again (one more read, not a wrong result). Both start bare: no `repo capacity run` around them, no norm run beside them.

**Must not change from the start of step 1 to the end of step 2**, in the whole checkout, ticket folder and replica arrivals included:

- every `📋️project.json`, `Cargo.toml`, `package.json`, `go.mod` and JavaScript lock (the graph members of `policy.json`), no such file added or removed;
- every `.ts`, `.tsx`, `.js`, `.mjs`, `.cjs`, `.mts`, `.cts`, `.patch`, `.feature` file (observed by graph inference);
- the set of native owners (no crate or package added, moved or removed) and the toolchain (bun, rustc, the `repo` binary: no install, no promotion);
- Rust sources and fixtures the steps compile (not a graph matter, but a changed unit is built twice and the verified cohort must be the built one).

Other machines' changes replicate into this tree, so the other sessions there have to be quiet as well; this machine has no switch for that which may be touched.

## Half-arrived change of 19:44-19:46 (g1-m14): fem editors do not compile

43 code files (fem 2d/3d editors, five norm windows, the drag-tool TypeScript twin, sequence and note tests). Checked by static reading on 23 December 20:30, not compiled:

- **fem 2d editor** (`…/◻️2d/…/✏️editor/📌️panels/🔍️inspection/🦀️.rs`) reads 12 labels that `🗣️terminology/🦀️.rs` does not define: `edge`, `end_node`, `spring_tx`, `spring_ty`, `spring_rz`, `fx_start`, `fy_start`, `fx_end`, `fy_end`, `fx`, `fy`, `delta_t`.
- **fem 3d editor** (same place under `🧊️3d`): 8 missing labels: `thermal_expansion`, `face`, `spring`, `fx`, `fy`, `fz`, `temperature_change`, `prescribed`.
- Both terminology files were not published with the change (2d last changed 3 December). A release build that contains the fem editors fails until they arrive or are written. Only labels and method names were checked; types and signatures in these files were not.
- The norm part (`LaneOverlays::resting`, `view_viewport_window_definition`) is completed separately.

## Release from `~/norm-frozen` while live does not compile (22:15, by reading; nothing built or run)

**Answer:** not ruled out, but not as it stands. Three bindings need work that has never been tried, the disk is short, and the accepted bytes would not be the ones released from live.

### What binds to the live root

| Item | Binding | For `~/norm-frozen` as root |
|---|---|---|
| repository root | `SEMIO_WORKSPACE_ROOT`, `REPO_ROOT`, else cwd | set both; `cwd` in the copy |
| `repo` binary | installed once per user; would reinstall itself from a root with other sources | `SEMIO_REPO_SELF_REINSTALL=off`, always |
| git | graph membership and admission run `git ls-files` in the root; the copy has no `.git` | `git init` in the copy (its own repository, no commit; a coordinator or owner word, the no-git rule names the shared one). Live has 2 tracked-but-ignored files, no manifest or script among them |
| `node_modules` | live: a link into the lane image; the lane has 134 absolute links into live sources (framework). The copy has only 75 relative workspace links, no packages | copy the 1.6 GiB and rewrite those links to relative ones. Whether the tool accepts a copied tree or wants its own install (download, owner word) is **not known** |
| `.venv` | present in the copy, interpreter in `~/.local/share/uv` | nothing |
| `.cache` (lanes, sealed graph, unit store) | none in the copy; created per root | new images and a cold graph plan (46 min seen in live, about 6 GB of memory); no reuse of live's units |
| replica daemon | only with `.cache/f/machine.json` | must stay absent: then nothing is published |
| bookings, estimates, toolchain, cargo registry | per user, shared | nothing; crates not yet downloaded would need the network |
| scope and font patches | `git apply --check` passes on the copy and on live | apply in the copy |
| generated registries, descriptors | part of the copy, state of the last sync | the steps rewrite them in the copy only |
| ticket scripts | `release-redescribe.ts` takes the root from its own path | it is **not in the copy** today: copy it into the copy's ticket folder first |

### Disk

Free now 30 GiB. Live's plan needs 41 to 45. The copy needs the same build (17 to 21 above the 24 GiB reserve) plus `node_modules` 1.6 and its own images and graph state (estimate 3 to 5): **46 to 50 GiB**. Retiring `p871e8` (9.5) and compacting `.cache/b/d` (6) give about 46; `~/norm-frozen` cannot be removed, it is the root. Short.

### What a success would mean

| Step in the copy | Proves | Again in live |
|---|---|---|
| wasm32 release compile of the five components | norm code and its closure build for the target | yes |
| re-describe from release bytes | descriptors can be made; size and font budgets | yes; never carry the copy's descriptors or catalogues into live |
| engines, fonts, tools | these jobs finish on this machine (none has yet), real memory peaks | yes unless their inputs are unchanged in live |
| hosted acceptance, 15 routes | the norm UI works hosted **on the framework of 23 December 14:38** | yes: live's IO, import/export and route changes are exactly what it tests |

Carried over: fixes to norm code and scripts found on the way, and the measured times and bookings. Not carried: any accepted artifact. A scoped acceptance feeds no hosting in either root.

Against waiting: waiting costs nothing and yields the only result that counts, at an unknown time.

### Recommendation

1. Do **not** set up the full release in the copy tonight.
2. After the norm runs, run part A of `release-frozen-print.sh`: a release `check` of the five components for `wasm32-wasip2`, plain `repo cargo` from live as the norm runs do it. No `node_modules`, graph, git or new lane. It shows wasm32-only compile errors, not linking, size, description or routes. Disk and time are not measured; stop below 26 GiB free. Whether `--lib` with these flags matches the component pass is not verified.
3. Part B only if live is still broken after a day and the owner gives the disk steps, the `git init` and, if needed, the install download.

## For the user's decision (with the plist question)

- Download of the crates `calamine` (0.36) and `lopdf` (0.44) from crates.io: dev-dependencies of `semio-s-plugin-norm-exchange` (import/export, g1-m21), not in the cargo home of the builds; without them a lock update with `--offline` fails. Sizes not checked. Not downloaded.
