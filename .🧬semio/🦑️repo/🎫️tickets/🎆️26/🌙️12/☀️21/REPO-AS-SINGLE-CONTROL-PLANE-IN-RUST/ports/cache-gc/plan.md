# Port of `repo cache gc` to Rust

`R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `GC` = `R/🏗️build/🧹️cache-gc`.

## What the TypeScript collector looks at

Entry: `GC/⌨️command/🟦️.ts` (`runCacheLedgerV1` → `runCacheLedgerCommandV1`), collector `GC/🏃️runner/🟦️.ts` (`collectCacheV1`), declared homes and budgets `R/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json` (80 areas, 4 roots, 22 retirements, 1 stray rule).

| Input | Content |
| --- | --- |
| Roots | `repository` = `.🧬semio/🦑️repo/⚡️cache` (32 GiB), `native` = `.cache` (8.9 GiB), `rust` = `.r`, `host` = `~/.l` (16 GiB). Each names its ignored entries and the age/quiet time of undeclared entries. |
| Areas with `collect` | Units are the children (depth 2: grandchildren) of the area directory, filtered by `units`. Each has `unusedAgeMs`, `quietMs`, `custody`, optional `guard`, `lease`, `pressure`, and a budget. |
| Areas with `managed` | Handed to an owner (see delegates). |
| Retirements | Every child of a retired directory, age 0, its own quiet time. |
| Strays | Ignored `.cache` / `.r` directories below member directories, found with `git ls-files`, refused when a volume is mounted in them. |
| Undeclared | Entries of a root that no declaration claims. |
| Machine budget | `--budget`, environment, `🎚️machine-budget.json`, default. Quota shares tighten the budgets of loose areas. |
| Pressure | `--reclaim=<bytes>` frees more, oldest first; `--resource=inodes` by file count and snapshot lane pruning. |
| Captures (`~/.l/3f08/c`) | Area `source-snapshots`. **`cache gc` does not collect it by age or budget** (`collectCacheV1` skips the id); only `--resource=inodes` prunes idle lanes (`R/🏗️build/📸️snapshot/🪨️lane-store`). |
| Compile lanes (`~/.l/3f08/x/*/m`) | Delegate `cargo`: unit hashes, incremental sessions, idle lanes (`R/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc`), then superseded published outputs (`GC/📤️published-outputs`, dead source cuts `GC/🪦️source-cut-products`). |
| Stored generations (`~/.local/share/semio/repo/g`) | **Not part of `cache gc`.** The installer retires them (`💻️client/🔌️mcp/📥️installation/🧬️generation/🧹️retirement`, already has Rust). |
| Stage overlays | `GC/🪣️stage-sweep` has no import in the collector. |
| Whole run only | dependency generations, orphan images and state roots (not in a dry run), CAS adoption and collection, machine bounds, automatic dedupe, tool pin verification. |

Delegates: `nx-tooling`, `graph` (mounted graph image), `cargo`, `test-evidence`, `remote-execution`, `remote-cache`, build backends (`R/🏗️build/🔌️backends`).

## What protects an entry

1. Its area is held: the area lease is busy (`custody: lease`), or a compiler runs below the rust image (partition `rust`).
2. A volume is mounted inside it, or a snapshot lane lock names a live process, or the lanes cannot be read (`guard`).
3. Its name carries a live process id (`custody: pid`), a SQLite file in it is locked, or a `*.queue` ticket names a live process.
4. It was touched within the quiet time. A time more than a day ahead does not count.
5. It is younger than the unused age and the area is within budget.
6. Under pressure, `pinned` areas are never taken.
7. Right before removal it is measured and probed again; a holder, recent use or newer files keep it.
8. A path outside the area directory is refused. Links are never followed; a link is unlinked.
9. One `cache gc` per machine (`GC/🛡️tool-pins`); pinned Cargo home paths.

### Gaps in TypeScript

- A unit with a directory that cannot be listed (`EACCES`) is measured partially and could be removed by age. **Fixed with part 1**: such a unit is held as `unreadable`.
- A walk cut at the entry limit (5 000 000) under-reports size and age; only `--resource=inodes` rejects it. Rust decides the same; the limit should become a holder when reading is ported.
- Areas without `guard` do not check for mounted volumes before removing. To be made strict in the Rust removal part.

## Does the TypeScript `--dry-run` change anything?

**Yes, so it was not run.** It removes no cache entry, but it writes lease tickets (area leases, image readers, the nx-tooling collector lease), writes and deletes `.atime-probe-*` files in area directories when a quota tightens them, opens SQLite files read-write and restores their times (change time moves), runs the delegates (the graph delegate opens the graph image), and the script frontend around it writes its own run state.

For the comparison, `collectCacheV1` can be called from a scratch script with its ports replaced (no leases, no image readers, no delegates, a stubbed SQLite probe, access times assumed reliable, no machine request): it then only lists, stats and reads. That covers the collect areas, retirements and undeclared entries. Delegates are compared one by one as each is ported.

## Texts (English and German)

`R/⚡️caching/💾️storage/🧾️ledger/📖️texts/🔣️.json`: `gc.*` (start, would, remove, held, quiet, changed, more, summary, seconds, managed, owner, lanesRetired, within, graph), `reason.*` (retired, undeclared, age, ageHours, budget, pressure), `machine.*`, `error.*`. Rust embeds the same file.

## Exit codes

0 done; 1 a removal or delegate failed, or a dedupe failed, or an argument is refused; 130 cancelled. `verify`: 1 on a mismatch. Native `--area=cargo-unit-hashes`: 2 for a mixed selection.

## Already in Rust

- `cache status`: ledger, areas, patterns, undeclared classification, size ledger, machine budget, shallow and deep disk observation (`GC/📋️status`).
- Compile lane unit hashes: collect, dry run, single flight (`semio_framework_repo_cargo_unit_hashes`, `…_cargo_gc_once`).
- CAS reclaim, in-use verdict (`GC/🔒️in-use`), idle admission (`GC/🛌️idle`), generation retirement, short base.

## Missing

Planner and holder rules; measuring walk with holder probes; area, retirement, stray and undeclared collection; removal; quota tightening in `gc`; arguments and JSON output; delegates nx-tooling, graph, test runs, remote execution, remote cache, backends, dependencies, published outputs; CAS adoption, machine bounds, dedupe, orphan sweeps.

## Parts

| Part | Content | Useful alone because | Proof |
| --- | --- | --- | --- |
| 1 | `⚖️cache-gc-decision`: holder rules, age/budget/pressure/inode plan, recheck before removal, report lines. Pure. | The rules that delete exist once in Rust. | Shared cases: real TypeScript collector on scratch trees, Rust, an independent Python model. |
| 2 | Parallel reader: walk, probes, areas, retirements, strays, undeclared; progress, cancellation; nothing outside the roots; no link followed. `gc --dry-run` for these. | Native dry run of the loose caches. | Same cases from disk; comparison with TypeScript on this Mac through the read-only harness. |
| 3 | Machine quota tightening (reuses `status` machine plan), `--reclaim`, `--area/--except/--within`, `--json`. | Dry run output matches the command. | Comparison. |
| 4 | Delegates, one at a time, dry run first (published outputs, test runs, nx tooling, remote, graph, dependencies, CAS, machine bounds). | Each replaces one script launch. | Per delegate. |
| 5 | Removal: recheck immediately before each, only below known roots, no links, mount check; single instance. Only after the comparison is accepted. | Replaces the script for the loose caches. | Scratch folders only. |
| 6 | Wiring into the Rust CLI (patch). | | |

## Part 2: reader, read-only dry run, comparison (2026-12-22)

Decisions taken in: walks cut at the entry limit keep the unit ("incomplete"), in both languages; source captures are an ordinary resource (`captures` in the ledger) whose removal is `plan-only` until enabled; the Rust plan writes nothing.

Who retires captures: `pruneCheckoutSnapshotsV1`, run by the capture code after every capture (keeps 3, at most 8 GiB, 20 GiB free floor). So captures are bounded; the collector adds age and budget on top.

Code: `📚️library/🏗️build/🔭️cache-gc-reader` (reader, parallel walk, machine facts, tests), `📚️library/🏗️build/🧹️cache-gc/📸️captures` (TypeScript capture facts).

Reproduce the comparison: `bun compare/collect.ts <workspace> > ts.json`; build `compare/scan.rs` as a binary against the reader, `scan <workspace> > rs.json`; `python3 -I compare/diff.py ts.json rs.json`. Run with every `SEMIO_*` variable unset.

Result on this Mac: 42 targets in both; same removals except one scratch directory whose owning process was alive during one run only. Two totals differ (`bin`, `playwright`): the TypeScript collector stops measuring a unit at its first recently used file, so units in use count far too small (Chromium: 0 B instead of 600 MB). Rust measures them completely.

Open for the removal part:
- Mounted volumes: check strictly in every area, immediately before each removal.
- Decide whether the TypeScript early stop goes (recommended: yes, for areas).
- Delegated areas, machine budget/quota, `--json`, sizes record, `--tasks`.
- Compiler and area leases cannot be asked without writing; the real collection takes them.
- `.cache/b/.native-birth-*.jsonl` is planned as undeclared by both; its owner should declare it or it goes after 14 days.
- Wiring into `⌨️cli/🧭️repo-cli`.

## Dependency generations and the failing preview (2026-12-22)

Sizes: `dependencies/exclusive.py` (physical extents, blocks no other folder of the store shares), use: `dependencies/facts.ts`. Both only read. GB = 10^9 bytes.

| generation | scope | use | exclusive GB |
|---|---|---|---|
| 2284918eb790 | `.` | recorded current, linked | 1.81 |
| b2b112e7b49f | `✏️s` | recorded current, linked | 1.59 |
| 82ef46a30b60 | `♻️mit-bestand` | recorded current, not linked | 0.39 |
| ec0f00547248 | `🌎️hub` | recorded current, not linked | 0.39 |
| 1b92c7421232 | `🎓️teaching` | recorded current, not linked | 0.36 |
| f8eaebda4983 | `🏢️semio-tech` | recorded current, not linked | 0.39 |
| ba27e1c383b4 | `.` (old) | provider of the four above | 0.53 |
| 07c216e0176d | `♻️mit-bestand` | linked, not recorded | 1.59 |
| a86a75cb0c29 | `🌎️hub` | linked, not recorded | 1.59 |
| 7af75b28d830 | `🎓️teaching` | linked, not recorded | 1.49 |
| 9b2b898443f0 | `🏢️semio-tech` | linked, not recorded | 1.59 |
| a9e7944cae84 | `.` (old) | provider of the four linked ones | 1.66 |

No process holds or runs from any of the twelve. Removing the five linked-family generations (after relinking) frees 7.92 GB. Rule patch: `dependencies/drift.patch` (not applied). Relinking returns four scopes to the builds of 02:23 on 18 December (same lockfiles, older root provider); synchronising those scopes against the current root would retire both families instead. The 21 December `all` synchronisation recorded the old generations without touching the links: that is the defect behind the state.

Preview: `.cache/b/p` is detached and `b/p/m/fleet-mobile` lies on the host volume below it. Writers that skip `cacheAreaHomeV1`: `🎛️dashboard/📱️mobile/📜️script.ts` and the Android ticket scripts. The collector now reports the areas of such a partition (`gc.unjudged`) and goes on.

## Work list after the comparison (2026-12-22)

- Publication: `📦️dependencies/📣️publication` journals records, pointers and links; an interrupted synchronisation finishes or reverts on the next one. After a hard crash the three can differ until then.
- `repo dependencies ensure` of 10:15 failed (fault `.cache/f/faults/42f65f57.log`, admission refusal that the event schema turned into a second error; `retained` is admitted now). Only `.` and `✏️s` have matching record, pointer and links; none of the twelve generations became free.
- Preview lists why each generation stays.
- `ignored_folders` in `🚶️walk`; checked against `git ls-files -o -i --directory`. git also lists folders that no rule hides but whose whole content is ignored.
- Storage tests: real faults were the missing `SEMIO_BUILD_MODE` in the compiler store environment and the holder census, whose implementation did not match its contract (`{pid, command, ageSeconds, sources}`, ports `leases/locks/open/process`; two `Holders` keys in the commitment schema, the second hid the first). Stale: heal test (verdict/reconcile replaced by re-quote with release proof), preflight rename.
- Not faults: folder runs share one build-test receiver (producer lifetime, install-scratch owner); the forwarding ingress test needs the repository test runner.
- Open: delegated areas, machine budget, `--json`, `--tasks`, size records, wiring patch, removal (last, switched off).

## Tests outside the folder runs (2026-12-22)

| test | verdict | done |
|---|---|---|
| launch, launch/nx | outdated: the collector interval doubles with every launch in a row (declared in the schema), the test ports had no streak | updated |
| tool-pins | outdated: `missingBefore` is a port now | updated, one case added |
| relink | outdated: the oversize-image message went with image retirement | assertion dropped, the publication ban stays |
| 📁️directory | real fault: an attached directory partition was reported `detached` | fixed in the runner |
| charge-preview | real fault: the persistent-state store could be planned for eviction and shrinking; `protected` never existed | TypeScript fixed; Rust: `machine-protected.patch` |
| snapshot-guard | `namespace.json` is there now | passes |
| 🏃️runner `🟦️.test.ts` | outdated: `guardedCacheUnlinkV1` never landed and would forbid every removal; the guarded traversal law is in `native-undeclared.test.ts` | deleted |
| 🎭️stage-overlays | outdated: its areas and the overlay volume `~/.lv` it names are gone | deleted; the writer lock stays covered by `🎭️stage-run/🧹️retention` tests |
| stage-sweep (3) | lost code: `collect.stages` on `source-snapshots`, the stage units and lock guard of the runner and the session-end release are gone (note of 14 December: `GET-XLSX-PLUGIN-WORKING-END-TO-END/snapshot-stage-gc.md`) | not restored: it makes real collections remove stage overlays again |
| 🪢️superseded | lost code, never stored (`lost-sources.md`, 16 December); design in `GET-CAD-PLUGIN-WORKING-END-TO-END/lane-growth-eviction.md` | not restored: it removes builds whatever their age |

## Who holds a leftover compiler image

Two designs. Older: holders `{pid, role, command, seconds}` (`commitment-leases-round11.md`, commit of 21 December 00:17), with `🫳️holders.ts` and `holder-wait.test.ts`. Newer: holders `{pid, command, ageSeconds, sources}` in `🚧️refusal.ts`, a second `Holders` block and `♻️retire/🧪️tests/holders.test.ts` (file of 22 December 02:10, commit of 03:05). The newer one is another worker's and counts. `🫳️holders.ts`, `holder-wait.test.ts` and `open-files.test.ts` were moved to it. One difference to their `🚧️refusal.ts`: it left `{holders}` and `{seconds}` literal in the `held` text; both are filled now. Waiting time is theirs (120 s). `HEAD` holds the mix of both. The scratchpad backups do not contain these files.

## Deleted test pairs and what covers their cases

| case | covered by |
|---|---|
| heal: verdicts agrees, free, foreign (other allocation, none, two, retiring), busy | `🎟️reservation/🧪️tests/🏷️outcomes` (new) |
| heal: held by persistent State; re-quoted only after release; rechecked under custody | `🎟️reservation/🧪️tests/🔏️proof` |
| heal: charge reduced by State rows | `🎟️reservation/🧪️tests/🟦️.ts` |
| heal: stale receipt consumes a busy image | `🔏️proof`, last test |
| heal: refusal names both values in English and German | `🏷️outcomes`, last test; the message had lost the values on 21 December while one caller still passed them, restored |
| rust-scope: 7 area selections, background or not, keep the image | `🧹️cache-gc/🧪️tests/🛡️image-custody` (new, same cases) |

## Stage wiring, superseded builds, machine budget (2026-12-22, in the tree)

Applied in this order, in one go, after "install done": `stage-wiring`, `superseded-after-stage-wiring`, `superseded-rust`, `machine-json`, `decisions`, `places`, then the run-record rule below (no patch file of its own). `superseded.patch` is the unused variant for a tree without stage wiring.

Stages:
- A stage goes only when 4 h unused, so neither the budget, `--reclaim` nor inode pressure takes a younger one. Its writer lock is taken before removal.
- Every run writes `.repo-stage-sessions.json` into the overlay. Session end releases only a record naming exactly that session.

Superseded builds:
- `set.json` gets `succeededMs` after the whole driver run. Only such a build replaces older ones.
- An older build goes without waiting for the quiet time (2 h) only when its run record says it is settled; without a record the quiet time applies, at planning and again right before removal. A record that lives, is broken or is foreign holds.
- The newest successful build of a set stays while its projects exist and it was used in the last 30 days; then age and budget apply.

Budget of `component-builds`: 6 GiB, to hold one interrupted build of the largest measured set, 5.4 GiB (`🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/lane-growth-eviction.md`). Taken from the `cargo-store` remainder (58 GiB stay), so partition and machine quota are unchanged. Correct it with a second measurement.

Places of the short root: read from `shortBase.collected` of the checkout snapshot schema. Missing or unreadable: only the present place, and the plan says so. Stages and source captures are scanned in every place; a folder with a foreign claim record is left alone, under a drive root a folder needs an own one; captures outside the present place are never removed. `r` (cargo lanes) and `g` (gradle home) have no collected area yet.

Open:
- No Rust is compiled, only parsed with `rustfmt`. Removal in Rust is off.
- The Rust reader writes no access-time probe, so it tightens no `quiet` area to its quota share and says `gc.unchecked … atime`. TypeScript probes.
- The Rust plan lists `source-snapshots` (stages) under `notPorted`, as it does delegated areas.
- Still to do: delegated areas (nx-tooling first), size records from a real collection, wiring `repo cache gc --dry-run` to the reader. `cache status --tasks` is already native.

## What a real collection would remove today (2026-12-22, 12:20)

From a read-only harness: the real collector with the machine budget, ports that only answer (leases and SQLite always free, so it lists more, not less). Delegated areas and the dependency-generation pass are **not** covered; the budget reports 22.66 GiB to evict there, mostly `dependencies`.

24 entries, 17301504 bytes. No stage, superseded build or capture. All are scratch folders of processes that are gone, about 1.1 h old: the declared rule of `scratch` (1 h unused, held while the pid lives), so not 4 h.

| path | bytes |
| --- | --- |
| `.cache/scratch/64883-process-64Y0Bl` | 0 |
| `.cache/scratch/67207-process-jWm9Mj` | 0 |
| `.cache/scratch/67275-process-M8oT6s` | 0 |
| `.cache/scratch/67286-process-ET0fOl` | 0 |
| `.cache/scratch/67298-process-h1VVaS` | 0 |
| `.cache/scratch/67307-process-s5jQTq` | 16384 |
| `.cache/scratch/67484-process-2SGeRJ` | 4263936 |
| `.cache/scratch/68190-process-lGX277` | 0 |
| `.cache/scratch/68297-process-otu73w` | 0 |
| `.cache/scratch/68508-process-pia6ID` | 4263936 |
| `.cache/scratch/69245-process-CkYrES` | 0 |
| `.cache/scratch/69426-process-bGxEcw` | 4263936 |
| `.cache/scratch/70501-process-NS3DdI` | 0 |
| `.cache/scratch/70747-process-qHRcsL` | 32768 |
| `.cache/scratch/70767-process-EmyFVB` | 32768 |
| `.cache/scratch/71089-process-L8xfAk` | 32768 |
| `.cache/scratch/71117-process-JX7gyo` | 32768 |
| `.cache/scratch/71690-process-xgmrO7` | 32768 |
| `.cache/scratch/72435-process-4TBZoU` | 32768 |
| `.cache/scratch/72486-process-cuAKb3` | 0 |
| `.cache/scratch/72498-process-yI3r8O` | 4263936 |
| `.cache/scratch/73385-process-8SwhpQ` | 32768 |
| `.cache/scratch/76987-process-Tgwd2Z` | 0 |
| `.cache/scratch/77004-process-bOuQPU` | 0 |
