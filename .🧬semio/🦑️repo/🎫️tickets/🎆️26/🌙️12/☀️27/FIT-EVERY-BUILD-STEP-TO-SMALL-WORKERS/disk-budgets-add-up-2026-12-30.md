# ⚖️ Do the disk budgets add up on a 256 GB Mac? (30 December 2026)

**In short:** no. What our own settings allow us to hold is at least 262 GiB on a disk of 228 GiB. 204 GiB are left after the 24 GiB floor, and the system, the person and the checkout need a part of that too. On the short machines the biggest thing that nothing gives back is the compiler image; only a new native program can trim it.

**Kurz auf Deutsch:** Nein. Unsere eigenen Obergrenzen erlauben mindestens 262 GiB auf einer Platte mit 228 GiB. Am meisten hält auf den knappen Rechnern das Compiler-Abbild; kürzen kann es nur ein neues natives Programm.

`L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `M` = `…/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh`. All sizes GiB. **Read** = from code and settings; **measured** = from a machine, with page and time; **inferred** = concluded.

## Who cleans by itself

| Collector | Starts below | Takes |
|---|---|---|
| Worker's own pressure run (`fleet collect`, TypeScript) | 41 free (18 % of the disk) | `worktree-cache`, `build-outputs` (3 days), `cache-images` = the whole `repo cache gc` |
| Healer `collect-disk` (mesh, TypeScript) | 24 free | the mesh's own tiers |
| Content store guard and service (TypeScript) | on writes and ticks | the store, down to what keeps 22.75 free (stage: 27.4) |
| `repo cache gc` inside it | with the above | ledger areas over budget; image areas by their owner |

## Areas we own, at their maximum (read; measured column cited)

| Area | Maximum | Declared in | Enforced by, when | Measured | Unattended | Installed native program |
|---|---|---|---|---|---|---|
| Compiler image `~/.l/<h>/x/p-16c1dec9` | 16 | `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json` | native unit collector, on request | 4.0 to 15.5 (`report-2026-12-30.md`, 30th 08:05-09:40; `disk-classes`, 28th 20:25) | **no**; the mesh may not remove it | **waits**: "hash area not supported" (m03 30th 18:14) |
| Rust partition `.cache/b/r` (units 24, cargo home 3, task results 3, tmp) | 96 | the same; ledger `🧾️ledger/🔣️policy.json` | `repo cache gc` / native | hub plain store 29.7 in lanes (`cargo-stores.md`, 28th 11:25) | plain store **not collected** (`cargo-stores-stage` not live) | partly waits |
| Dependencies `.cache/b/d` (includes remote-execution worker 5.5) | 32 | budget policy | TS, superseded generations, `repo cache gc` | m18 16.4 to 19.8 (`disk-classes`); content 14.3 (`dependencies-size.md`, hub 28th) | yes, superseded only | works |
| Products `.cache/b/p` | 24 | budget policy, ledger shares | TS, `repo cache gc` + give-back | all images of `.cache/b`: m17 25.9, m22 34.8 (`disk-classes`) | yes, not while attached | works |
| Tools, graph, state, diagnostics, task graph, leases | 19.6 | budget policy | TS, ledger | part of the line above | partly | works |
| Content store `~/.cache/semio/cas` | worker 6.75, **builder (default) 20**, cache host 60 and more (claim 70 % of free room, ceiling 114) | `L/🏗️build/🗄️cas/🧬️schema/🔣️.json` | TS guard and collector | m21 23.3, m06 19.2 (28th 20:25); m11 17.3, m02 17.2, m06 12.3, m07 10.8 (healer, 30th 17:25-18:13, whole `~/.cache/semio`) | yes | works |
| Ledger folders in checkout and cache root (run records 6.5, …) | 34.6 | ledger | TS, over budget, with the loose quota | hub `.cache/f` about 5 (`cache-f-table`, 30th 02:37); workers: logs and caches 0.7 to 3.3 (28th) | yes | works |
| Source snapshots `~/.l` | 8 | ledger | TS, at the next capture, or on request | rest of `~/.l`: m20 18.2 (28th, clones in full); 0.0 to 0.3 on m02/m03/m07/m20 (30th 18:16) | **no** (a law asks for a person) | works |
| Rescued files `~/.l/.r` | 4 | ledger | never removed | not measured | no, on purpose | works |
| Stage overlays in `~/.l` | **no size limit** (72 h, two newest stay) | disk recovery bounds | TS, `repo cache gc` | hub: up to 3.5 to 4.5 each, mostly shared (design page 29th) | yes | works |
| Compiled Wasmtime cache | 8 | disk recovery bounds | TS, `repo cache gc` | not measured | yes | works |
| Type check state | no size limit (orphans by age) | bounds | TS | hub 0.86 (29th) | yes | works |
| Stages `~/.local/share/semio` | no limit, **work** | | never | 0.4 to 14.8 (28th) | never | |
| Checkout, sync state | not ours to collect | | never | checkout 20.1, sync 2.7 (m20, 28th 20:25) | never | |

## The sum

The line to stay above is 24 GiB free: below it the hourly emergency step of the installed mesh removes the whole Rust cache `.cache/b/r` (main session, 30th 19:20, from the visible log ends of eight workers: 12 times, 11.5 GiB together, 7.6 GiB on m18 at 17:56; **not checked by me**). The next build fills the disk again.

| On a 228 GiB volume | GiB |
|---|---|
| Images 187.6 (with compiler) + content store 20 + ledger folders 34.6 + snapshots and rescued 12 + Wasmtime 8 | **262.2** (worker role 249, cache host 302 or more) |
| Disk minus the 24 GiB line | 204 |
| Over, even with an empty system | **+58** |
| `.git` (up to 27.3 on m20, m02, m16; main session, 30th) | 27 |
| Room for a second copy of its largest pack (the pack of 30th 18:12: 9.3) | 9 |
| Sync state (m20, 28th); the working tree beside `.git` is **not counted** (not measured apart) | 3 |
| System, apps, swap (**inferred** lower bound: used minus everything counted; m20 41, m15 98) | 41 to 98 |
| Room left for us, before any file of the person | 67 to 124 |
| Over | **+138 to +195** |

The maxima are ceilings of sparse images and shares, not what is used: m20 held about 47 of ours (28th). The fault is that nothing promises it stays so. The size of `.git` and its packs is not ours to cure.

**A split that adds up (proposal, not built):** line 24, system and swap 60, `.git` 27, second pack 9, working tree and sync 8, the person 20, ours 80 = 228. Ours: compiler 10, rust units 14, dependencies 16, products 10, tools and other images 8, content store 8, ledger folders 8, overlays, snapshots and rescued 6. All but the line, `.git` and the pack are assumptions to decide.

## Still missing against 24 GiB

The stage moves one area only: the content store starts to give way at 27.4 free. Not covered:

1. **The Rust cache is not trimmed in order before it is removed whole.** Needed: the oldest lanes of `.cache/b/r` go first, from about 28 free, well before the emergency step. `cargo-stores-stage` only finds the plain store and frees what is above its budget of 24 GiB; on a worker that is nothing. This is the next TypeScript stage to build; not built.
2. **The compiler image** (4 to 15.5): native.
3. **Dependencies and products images** while something holds them: only superseded generations and unattached images go.
4. **`.git`, its packs, the system and the person's files:** not ours. With them as measured, a worker can fall below 24 with every area of ours inside its limit.
5. **Stage overlays and type check state** have no size limit.

## Why the machines do not free what they see (30th 18:16, question of the coordinator)

1. **Views and placed images are the same bytes.** `build-views` counts all of `~/.l`, `placed-images` are the `fixed.dmg` below `~/.l/<h>/x/` (`M/🟨️.mjs`, `meshDiskPlanV1`, `meshPlacedImagesV1`). Measured differences: m02 0.3, m03 0.2, m07 0.2, m20 0.0. So there are no young views worth anything there: it is the compiler image.
2. **The mesh never removes these images.** `repositoryOwnedImages` = `c d g l n o p r s t` (mesh schema): every `.cache/b` image and the compiler image (`p-16c1dec9` → `p`) is "held: the repository manages it". That guard is right for partitions with a ledger; it was not changed.
3. **The words `image-held` and `not-aged` are no findings.** The list of blockers takes them from the tier number (tier 5, tier 4), without looking at a holder or an age.
4. **`build-views` can only remove `*.checkout` records** (a few bytes), while its count covers the whole tree.
5. **`collect-disk` fails** because every run that ends below 24 free counts as failed, and on these machines what is big is either "count only" (`user-cache`, `worktree-source`), or one of the images above. Measured (`healer-effect.py 48`, 30th about 18:20): m03 50 of 50 failed, m02 47 of 47, m20 47 of 47, m06 46 of 46.
6. **Rebuildable and unused:** the compiler image is rebuildable; whether a worker still compiles into it was **not checked** (on the hub no compile since about 22 December, `cargo-stores.md`). Whether the `.cache/b` images of m18 (16.9) are in use was not checked.

## The stage `store-keeps-the-floor-stage`

The store kept 22.75 GiB free on a 228 GiB disk: **below** the 24 GiB floor. Worker and builder now keep free what the cache host already keeps: 28 GiB, at most 12 % of the disk (27.4 on 228). It moves only the store's limit; the reserve and the refusal of writes are unchanged. On large disks the reserve is already higher, so nothing changes.

**Gain (inferred from the formula, sizes of 30th 17:25-18:16; real gain less, pinned, leased and linked content stays):** the limit falls by up to 4.75 on m06 and m11, 2.75 on m07, 0 on m02, m03, m20 (their limit is already the minimum of 1 GiB). Price: a smaller store on 256 GB machines, already before the line: it may not grow past the size that leaves 27.4 free (builder: affected below about 47 free; 36 of 1,384 capacity rows fall, none rises).

**Not solved by it:** m02 still holds 17.2 in `~/.cache/semio` although its limit is 1 GiB by the formula. Why was not found (the m03 dry run says 4.9 of 5.0 is held by the unit cache).

**Second form of the stage (30th, about 21:00): no native input any more.** The rule is now `sizing.fleetKeptFreeBytes`, which TypeScript adds to the store's settings from the mesh's own numbers (floor 24 + margin 4). The schema file and the native status fixture are out of the stage; `stage-reach.py` says `clean`, 12 files. The native status does not apply the rule, so where it binds (256 GB disks) it shows a higher limit than the one in force.

**Checks on the second form:** law `work-stays` 11/0 in the sandbox. **Not run:** the nine store test files (withdrawn from the queue on the hub freeze), red on live for the new test text, type check. `would-promote.py` gave exit 2 (the capacity gate asked for a retry), so promotability is **not shown**. Landing renews the tools (window) and restarts cache and scheduler. **The stage is not ready.**

**Checks on the first form (30th, do not carry over):** store tests 78/0, status 6/0, recovery 34/0 (live 34/0), kept-free 5/0 (3 red with live's settings), `would-promote.py` exit 0; fleet-collect content store 2 red of 4, the same two on live.

## For the native release list

**Trim the compiler image.** The installed program cannot collect the funded compiler lane on macOS ("hash area not supported"), and no other collector may. *Measured:* the image takes 4.0 to 15.5 GiB per worker. *Not measured:* how much inside is free or idle on any worker; on the hub 2.0 of 12 GiB capacity were used (29th). *Inferred:* giving back an unused lane whole returns its image size (m07 15.1, m02 12.8, m20 12.5) at the price of one cold build.

**Bound the plain Rust store.** The native `watch::plan` judges `.cache/b/r/m` by the free room of the volume, not by its budget of 24 GiB. *Measured:* hub lanes 29.7 GiB. *Inferred:* about 6 GiB on the hub; unknown on workers.

**Show the new limit.** The native status must apply `fleetKeptFreeBytes` too (the larger of it and the role's `keepFreeBytes`); until then it shows a higher limit than the one in force on 256 GB disks. No gain in bytes.

## Not stage, but worth a decision (TypeScript)

- The mesh should name the real reason (`repository-managed`, `records-only`) and the healer should not start `collect-disk` again for a machine whose every blocker is one of these. Saves about 500 failed runs in two days; frees nothing.
- The default store role is `builder` with a floor of 20 GiB, sized for a large disk. A share-of-disk bound on role floors would lower the static maximum (by up to 4 for builder, 44 for cache host); it needs the same change in the native status.
