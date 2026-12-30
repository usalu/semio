# 🧪️ Supervised try of the self-freeing on a real full partition (plan, 29 December; not run)

## 1. Set-up

- One sparse APFS image of my own, 2 GiB: `~/.local/share/semio/dependencies-try/volume.sparseimage`, mounted at `…/dependencies-try/m` (`hdiutil attach -nobrowse -mountpoint`). Nothing else may be written outside it (see 5).
- On it a private repository (`SEMIO_PRIVATE_REPOSITORY_PARENT=…/dependencies-try/m`), backend `directory-partition`: the kind g1-m06 has. Its `dependencies` partition is born with a **2 GiB counted limit** through `openNativePlatformStorageV1` (the receipt pins the size; no code or policy is changed for the try).
- Invented generations of 200 MiB, one pointer (its size sets the install's need, 230 MiB), mtimes ten days old unless said: **named** (pointer), **unnamed** (must go), **open file** (a child of mine holds one), **working directory** (a child of mine stands in it), **unfinished** (no ready marker, written just now), **abandoned** (no marker, old; must go). Filled with a package cache until over the limit.
- **"An install"** is a driver calling `withGrowableJavascriptDependencyStorageV1`, the wrapper every real install goes through, with a body that writes one invented generation. A real `bun install` cannot run on 2 GiB: it refuses a declared capacity below 22,080 MiB. So the try proves the freeing and the wrapper, not the bun producer.
- First the same state against pure live: expected "capacity exceeded" (m06's refusal). Then with the stage.

## 2. What must be shown

A SHA-256 manifest of every generation before and after. Phase A: only unnamed and abandoned are gone, the other four are byte-identical, the body runs and succeeds. Phase B: all removable already gone, limit still exceeded: refusal that names what fills. Phase C: add **one that cannot be read** (mode 000).

**What the code will do in C (read, not run):** an unreadable directory or ready marker makes the collector remove **nothing at all** ("no readable binding record"), so it cannot sit in phase A next to "the unnamed goes". **Defect found:** with a readable marker and an unreadable `node_modules`, the generation counts as unused and would be deleted (the removal chmods it). That breaks "unknown is kept". Proposed fix before the try: a generation whose tree cannot be listed refuses the collection, with a law.

## 3. Times

- Check before an install with room (what every install pays): 5 repeats, wall clock of `freeJavascriptDependencyPartitionV1`. It walks the tree, so once with the 6 generations and once with 200,000 small files added, to get a cost per entry.
- The freeing: 1 run, total and per step; `lsof` timed separately (5 repeats), the host load noted.

## 4. Taking it away

Kill my two children (by pid and start time), let the private repository retire, `hdiutil detach` only the device that `hdiutil info` lists for my image path, delete `dependencies-try/`. Before and after, saved: `hdiutil info` (image paths and devices); of the hub's `.cache/b/d`, read only: SHA-256, inode and mtime of `fixed.dir` and `image.json`, the names in `m/j` and the SHA-256 of `m/pointer/*`. Anchor and receipt must be identical. Names or pointers that other sessions change meanwhile are listed with their time.

## 5. Touched outside my folder

The code takes its partition from the repository root of the call, so it can be pointed at the private one; the real `.cache/b/d` is not an input. Verified so far only for a private directory partition in the sandbox (store law, exit 0). Outside the folder:

- lease registry: redirected into the folder (`SEMIO_LEASE_REGISTRY_DIRECTORY`);
- read only: the process table, open files of this user's processes (`ps`, `lsof`), the hub's Nx toolkit in `.cache/b/t` (every private repository reads it);
- written by the test machinery as for any test: hub-slot and capacity bookings, the run record below `.cache/f/runs`, the stage overlay below `~/.l`, shared runtimes in `~/Library/Caches/semio`, possibly a short root `~/.l/<4 hex of the private path>`;
- the sandbox start also removes test sandboxes of **dead** processes in the usual parents (every test run does this);
- the system's list of mounted images gains mine while it runs.

The driver lives in a stage of its own on top of `dependencies-frees-itself-stage`, never landed. Not written yet.

## State, 29 December 01:15

- Driver `dependencies-try/driver.test.ts`, runner `run.sh` (builds the never-landed stage fresh, makes the image, snapshots before and after, takes everything away), `dry-start.ts`, `sweep-list.ts`. **The driver has not run**; its first run may show mistakes in the driver itself.
- Sizes: counted limit **1 GiB** on the 2 GiB image (a 2 GiB limit could not be overflowed there), generations of 100 MiB, package cache 480 MiB, 30,000 small files for the second timing.
- Dry start (run, exit 0): repository, both partitions, store, lease, control and registry folders are below `~/.local/share/semio/dependencies-try/m`. Outside only the short root `~/.l/0fd4`, which the driver never opens.
- The driver creates its private repository through the sandbox harness, whose start removes dead sandboxes. List at 01:10: **0 dead, 0 without owner, but 3 images classified "leaked"** below `~/.l/3f08/pool-2/.cache/test-sandbox/r5r7RyW`, a folder that no longer exists (`b/o…/fixed.dmg`, `b/l/fixed.dmg`, `b/o/fixed.dmg`). A sweep would detach them. They are not mine to judge: `run.sh` stops on them.
- Siblings of the unreadable case: unreadable directory, ready marker, `node_modules` or scope folder (also of the current generation) stops the whole collection; an unreadable or foreign entry further down keeps that generation and what it borrows, the others go; a broken link and a sealed read-only tree are readable. The same checks are in the store's own collector inside an install.
- An unreadable **directory** also stops the meter that measures the partition, so there nothing is measured, freed or installed; the refusal then carries the host's error with the path and, now, the sentence that names the generation in the chosen language.

## Separate fault on live: an unreadable directory stops the meter (no stage)

`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📏️usage/🟦️.ts`: only `ENOENT` and `ENOTDIR` count as vanished (line 21, `vanished`). `measureNativeDirectoryUsageAsyncV1` (line 68, `port.list`; line 78, `port.stat`) and `measureNativeDirectoryUsageV1` (line 105, `readdirSync`) pass `EACCES`/`EPERM` on. The directory meter measures before every admission, also in `reclaim` mode, so one unreadable directory anywhere in a folder partition stops every opening: no install, no collection, no freeing. Read in the code and derived; not run.

## Run without the sandbox harness (replaces the stage route)

`run.sh` lays the stage files and the driver into a mirror inside the image (`mirror.py`) and runs `bun test` there through `bounded.py`: no `repo stage test`, no preload, no `privateRepositoryWorkspaceV1`, so no start-up sweep. Checked without running: every import resolves (`bun build`, 4,234 modules). One live importer also loads the live `🪴️image-growth` beside the mirrored one; the driver calls the mirrored wrapper. The three attached images stay untouched; the before/after list shows it.
