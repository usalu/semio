# 💽️ Disk classes per worker: what may go, what may not (28 December 2026, 20:35)

Source: mesh verb `status`, read 20:25; each machine counts itself, the time of the count is in the last column. GiB. "Incomplete" counts miss folders, so sums are lower bounds. Clones that share their blocks are counted in full, so freeing them can give less. Script: `disk-table.py`.

**Do not add up the class names of the mesh** (`build-views`, `placed-images`, `build-images`, `retained-births`): `build-views` covers all of `~/.l` and `retained-births` all of `.cache/b`, images included, so each image appears twice. This table counts it once.

| Worker | free | to 24 | compiler image `~/.l/…/x` | images `.cache/b` | rest of `~/.l` | `~/.cache/semio` | rest of `~/.cache` | `~/.local` | `~/Documents` without images | temp folders | logs, small caches | count |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| g1-m01 | 7.7 | 16.3 | 0.0 | 1.1 | 13.8 | 4.1 | 5.8 | 2.0 | 66.1 | 2.0 | 1.4 | incomplete 19:40 |
| g1-m02 | 20.1 | 3.9 | 9.3 | 4.1 | 2.7 | 2.6 | 13.9 | 1.8 | 8.0 | 8.3 | 1.1 | incomplete 19:34 |
| g1-m03 | 14.2 | 9.8 | 3.1 | 0.4 | 3.7 | 7.4 | 1.9 | 1.3 | 18.0 | 3.9 | 1.1 | incomplete 19:42 |
| g1-m05 | 8.8 | 15.2 | 0.0 | 0.0 | ? | 0.0 | ? | ? | ? | 0.0 | 1.5 | incomplete 19:51 |
| g1-m06 | 13.0 | 11.0 | 7.9 | 6.8 | 2.2 | 19.2 | 1.6 | 2.5 | 8.8 | 2.3 | 0.8 | incomplete 19:33 |
| g1-m07 | 22.8 | 1.2 | 10.4 | 2.2 | 2.8 | 15.3 | 0.0 | 2.2 | 7.5 | 5.5 | 0.7 | incomplete 19:35 |
| g1-m08 | no answer | | | | | | | | | | | |
| g1-m10 | 26.2 | 0.0 | 9.6 | 3.7 | 19.5 | 4.2 | 2.4 | 1.8 | 68.2 | 26.7 | 1.1 | incomplete 19:34 |
| g1-m11 | 31.4 | 0.0 | 6.3 | 5.7 | 44.1 | 3.0 | 5.9 | 2.4 | 66.5 | 8.9 | 1.4 | incomplete 18:28 |
| g1-m12 | 21.5 | 2.5 | 5.5 | 0.7 | 22.8 | ? | 23.8 | 14.8 | 48.9 | 4.5 | 3.3 | incomplete 19:33 |
| g1-m14 | 35.6 | 0.0 | 1.3 | 1.6 | 18.8 | 2.4 | 0.0 | 2.4 | 106.9 | 3.1 | 1.9 | incomplete 16:02 |
| g1-m15 | 19.0 | 5.0 | 8.9 | 5.0 | 17.4 | 8.1 | 0.0 | 2.1 | 57.6 | 11.3 | 0.9 | complete 19:28 |
| g1-m16 | 34.4 | 0.0 | 6.1 | 2.0 | 3.2 | 5.9 | 8.2 | 2.2 | 13.2 | 9.5 | 0.7 | incomplete 07:26 |
| g1-m17 | 38.0 | 0.0 | 15.5 | 25.9 | 2.8 | 8.5 | 8.3 | 0.9 | 28.0 | 3.7 | 1.3 | incomplete 16:10 |
| g1-m18 | 18.1 | 5.9 | 4.2 | 19.8 | 8.7 | 1.9 | 0.6 | 2.3 | 43.6 | 3.7 | 2.2 | incomplete 19:57 |
| g1-m20 | 4.3 | 19.7 | 13.4 | 2.5 | 18.2 | 6.2 | 61.9 | 4.5 | 54.9 | 19.4 | 2.2 | complete 20:18 |
| g1-m21 | 62.6 | 0.0 | 0.0 | 0.0 | ? | 23.3 | ? | ? | ? | 0.0 | 29.4 | incomplete 01:00 |
| g1-m22 | 27.4 | 0.0 | 9.8 | 34.8 | 4.7 | 17.4 | 1.0 | 0.4 | 38.3 | 19.7 | 1.4 | incomplete 10:02 |

"To 24" = missing up to the floor. `~/Documents` contains the checkout (18 to 23 GiB with `.git`) and the person's own folders; never touched.

## What each class is

| Class | Can be made again? | May go under pressure? | What stops it today |
| --- | --- | --- | --- |
| `~/.cache/semio` (content store `cas`) | yes, from the fleet or by building | yes, except what is linked, pinned or leased | runs only when asked for; owner remote-cache-exec (asked 20:20). On g1-m03 4.4 of 4.5 GiB were "unit-cache-held" |
| compiler image `~/.l/…/x/p-16c1dec9` | yes, at the price of cold builds | idle lanes yes, the whole image only by decision | the class `unit-cache` answers "hash area not supported by the installed repo program" on m02, m03 and m20: **needs a new native binary (user)** |
| images `.cache/b` | yes | slack yes; whole only when free | `image-held`, see below |
| rest of `~/.l` (source cuts `c`, lanes `s`) | yes | source cuts beyond the newest and without holder | the class `overlays` protects `c`, `s` and `x` as a whole and does not even measure them; cuts are pruned only at the NEXT capture. Budget in the ledger: 8 GiB; g1-m20 has 18 (clones counted in full) |
| logs, small caches | yes | yes | works, 1 to 3 GiB |
| rest of `~/.cache`, temp folders | unknown, partly people's work | **no** | by name only, and none of these names is known to be ours |
| `worktree-source`, `.git`, `~/Documents` | no | **never** | – |

`overlay-collector-stage` frees nothing on g1-m03 and g1-m20: there are no stage overlays there. It matters where stages are run (hub, m10, m18).

## Who holds images

Only g1-m20 could be asked (`leases status`, 20:33); m06 and m18 had no memory for the query, m17 and m22 were not promoted.

| Image on g1-m20 | GiB | Holder | Alive? |
| --- | --- | --- | --- |
| compiler `p-16c1dec9` | 13.4 | no lease seen | – (mounted) |
| products `.cache/b/p` | 2.5 | five MCP servers of AI sessions (`dev mcp stdio os`), shared, for 4.6 to 18.4 hours | yes, their parents were not checked |
| tools `t`, dependencies `d`, diagnostics `o` | – | `repo` services and one `dependencies sync` (24 min) | yes |

So as long as one AI session is open, the products image cannot be given back. A server that only READS a published product should not hold the image for its whole life. Probably the same on m22 and m17 with 23 to 27 GiB in `.cache/b` (inferred).


## Which machine can reach 24 GiB with what is safe

"Safe" = content store without its held part, logs and small caches, source cuts without holder. "At most" = the table's figure; what is held is not known, so the true gain is smaller. Compiler and cache images are not counted as safe: emptying them costs cold builds.

| Machine | Missing | Safe, at most (store + logs + rest of `~/.l`) | Verdict |
| --- | --- | --- | --- |
| g1-m07 | 1.2 | 15.3 + 0.7 + 2.8 | yes, by the store alone |
| g1-m06 | 11.0 | 19.2 + 0.8 + 2.2 | probably, by the store alone |
| g1-m15 | 5.0 | 8.1 + 0.9 + 17.4 | probably |
| g1-m12 | 2.5 | ? + 3.3 + 22.8 | probably |
| g1-m02 | 3.9 | 2.6 + 1.1 + 2.7 | doubtful: 6.4 at most |
| g1-m18 | 5.9 | 1.9 + 2.2 + 8.7 | doubtful: hangs on `~/.l`; its image `d` holds 19.8 |
| g1-m03 | 9.8 | 7.4 + 1.1 + 3.7 | doubtful: 4.4 of the store were held |
| g1-m01 | 16.3 | 4.1 + 1.4 + 13.8 | **not to be expected: 19.3 at most, 13.8 of it uncertain** |
| g1-m20 | 19.7 | 6.2 + 2.2 + 18.2 | **not to be expected: 26.6 at most, 18.2 of it uncertain (budget of the cuts: 8)** |
| g1-m05 (Windows) | 15.2 | not counted | **unknown; its count holds almost nothing** |
| g1-m08 | ? | no answer in 45 s | unknown |

**For the user, by name:** g1-m20 (61.9 GiB in the rest of `~/.cache`, among it `semio-wfc`; 19.4 in temp folders, among it `/private/tmp/wfc-build-cs.sparseimage` with 10.8) and g1-m01 (66.1 in `~/Documents`, checkout included). Only their people know what may go.

## To build, in this order

1. Class `source-snapshots` for `repo fleet collect`: the collector exists (the disk recovery's writer of the same name), it is only not offered; it must report blocks really freed. Then, after two read runs, part of the clean-up under pressure.
2. AI servers give the products image back after reading (owner of the server to be asked; largest gain on m17 and m22, inferred).
3. Content store under pressure: remote-cache-exec.
4. Compiler image: needs the new native binary (list for the user).

## Content store below the floor: answer of remote-cache-exec (20:55)

Stage `store-shrinks-below-the-floor-stage` (theirs; test running). On live the disk recovery passes no store size to the store's limit, so the limit stays at 20 GiB (60 with the role `cache-host`) however full the disk is: `cas-lru` freed 0 B on m06 at 9.75 GiB free and 0 B on m20 at 4.19. With the stage, unit-cache entries that are neither pinned nor leased go too, oldest first; they can be rebuilt or fetched, at the price of compile time. Pinned, leased and hard-linked content stays.

| Machine | Missing (20:25) | May go at most, by their calculation (95 % held assumed) | Enough by itself? |
| --- | --- | --- | --- |
| g1-m07 | 1.2 | 3.1 | yes, if at least 1.2 of it is really freed |
| g1-m06 | 11.0 | 13.7 | close: 80 % of it would have to be freed, and at 9.75 GiB free the gap was 14.3 |
| g1-m20 | 19.7 | 7.4 | no |
| g1-m03 | 9.8 | 3.6 | no |

These replace the store figures in "Which machine can reach 24 GiB" above. Really freed will be less (40 % of the new limit stays with the holders). Open: why g1-m20 has the role `cache-host`; how old the held entries on m03 are.

Order in `🧹️disk-recovery/🔌️real/🟦️.ts`: `store-never-compacted-by-recovery-stage`, then theirs, then `overlay-collector-stage` (other lines each).

## g1-m20 and g1-m03: what is ours, folder by folder (21:20)

From the same saved counts (20:25). GiB. "At most" = the size; the real gain is smaller wherever content is in use, linked or cloned.

### g1-m20: 4.3 free, 19.7 missing (count complete)

| Ours and rebuildable | At most | What it waits for |
| --- | --- | --- |
| compiler image `~/.l/3f08/x/p-16c1dec9` | 13.4 | new native binary; emptying it costs cold builds |
| source cuts and lanes, rest of `~/.l` | 18.2 | class `source-snapshots`; clones counted in full, real gain unknown |
| content store `~/.cache/semio` | 6.2 | `store-shrinks-below-the-floor-stage` |
| products image `.cache/b/p` | 2.5 | five AI servers hold it |
| run logs 1.0, small caches of the checkout 1.1 | 2.1 | goes today, by age |

Without the cuts that is 24.2 at most, so 19.7 would be possible on paper, but only by emptying the compiler image and nearly the whole store. **Not a plan; realistic is a part of it.**

Ours, but not to be made again, so it stays: checkout 20.1, state of the sync 2.7, `~/.local/share/semio` 4.5 (stages may hold unsaved work).

**Left for its people:**
1. `~/.cache` beside our store: 61.9, among it `semio-wfc` (how much of it is `semio-wfc` is not in the count).
2. `/private/tmp`: 15.0, nearly all `wfc-build-cs.sparseimage` (10.8) and `wfc-build-cs-host-capacity` (2.5 or more). The second one is an image our tools made for that work; whether the work still needs it, only its people know.
3. `~/Documents` beside the checkout: about 30.
4. The user's temp folder: 4.2, contents unknown.

One answer to 1 or 2 is enough for the floor, or nearly so.

### g1-m03: 14.2 free, 9.8 missing (count INCOMPLETE: 73.3 not walked yet)

| Ours and rebuildable | At most | What it waits for |
| --- | --- | --- |
| rest of `~/.l` | 3.7 counted so far; 27.5 GB in the complete count of 05:10 | class `source-snapshots` |
| content store | 3.6 by remote-cache-exec's calculation (store: 7.4) | their stage |
| compiler image | 3.1 | new native binary |
| small caches of the checkout 1.0, products image 0.4 | 1.4 | partly goes today |

**So g1-m03 does not belong on the user's list yet.** First the count has to finish and the plan of `source-snapshots` has to be read. If it is still short then: `~/Documents` beside the checkout (79.4 GB at 05:10), `~/Library/Caches` beside ours (about 13.5; which programs is not in the count), Android and Xcode data (`~/Library/Android` 4.6, `~/Library/Developer` 3.0, `~/.android` 1.4).

Not counted as ours for lack of proof: every folder whose name does not show that our tools fill it.

### The role `cache-host` on g1-m20 (remote-cache-exec, 21:30)

Calculated for 4.19 GiB free and a store of 8.6 GiB: on live the limit is 60 GiB (20 without the role); with `store-shrinks-below-the-floor-stage` it is 1.0 GiB in both roles. So the role costs nothing once the stage is live; nothing is changed on m20 by hand. A cache server that ran once leaves the role for 7 days; shortening that is on their list.

## g1-m18 (21:42): 13.5 GiB free, 23.1 (24.8 GB) at 19:13

| What | 19:57 | 21:00 | |
| --- | --- | --- | --- |
| `~/.l` | 12.9 | 23.4 | **the only folder that grew by more than 0.2 GiB**; both counts incomplete, clones counted in full |
| images `d` 16.4, compiler 4.1, products 3.4 | same | same | |
| data volume | 167.2 (20:25) | 171.8 (21:42) | swap volume unchanged at 43.0 |

- Mounted below `~/.l`, outside our checkout folder `3f08`: `raster/o/…` (two images), `raster-bundle/.cache/b/{l,p}`, `o/3f08/x/p`. Running: `… raster release --component-source=…` (45 min, with Cargo) and `dev browser-describe stdio-bim` (10 min, with Cargo); three Codex sessions are marked "working".
- So the growth is most likely the raster release and its own copies (inferred from place, time and processes; which folder in `~/.l` grew is not in the count).
- Why the clean-ups free nothing: they ask only for the class `cache-images`; the images are mounted and in use. `~/.l/raster*` belongs to no class. By the ledger, undeclared folders of `~/.l` go after 7 days unused.
- Ours and rebuildable: content store 1.9, logs and small caches 2.2; the source cuts in `~/.l/3f08` are part of the 23.4, size unknown.
- For its people: `~/.l/raster`, `~/.l/raster-bundle`, `~/.l/o` once the release is through; `~/.dwg-work` (4.6).

**Never offer as room:** `~/semio-g1-m02-setup` on g1-m02 (10.0 GiB). Probably the only copy of unpublished edits of 11 December; back up first. General rule: a folder nobody has looked into is never named as room, only its size.
