# 🧹️ Who holds the disk, and why the clean-up frees little (2026-12-23)

Read and dry runs only. No real clean-up, no download. Sources: `🗑️generated/gc-real.log`, `repo cache gc --area=dependencies --dry-run`, `repo cache dedupe` declaration, file system facts under `.cache/`.

## Why "19.62 GiB to evict" and almost nothing goes

1. The number is arithmetic, not a plan. For every partition the collector does not measure what is evictable (`evictableBytes: null`), so the planner counts **everything above the share** as "to evict", pinned content included.
2. The shares are the floors. The host is about 28 GiB below its 41 GiB reserve, so the budget collapses to the sum of all store floors (2 + 1 + 0.5 + 0.5 + 1 + 0.25 + 0.25 + 0.25 + 0.06 + 5.02 + 0.25 = 11.09 GiB). `dependencies` gets its floor of 512 MiB. The seven generations in use alone hold 10.4 GiB, so this quota can never be met. 5.02 GiB of the collapsed budget is the floor of `darwin-compiler-parent`, which holds 0 B.
3. The note "an image of 512.00 MiB would fit" was wrong for the same reason: an image smaller than its content was offered.

## Table

| Area | Bytes | In use by | Restorable offline | Why it stays | Decision |
| --- | --- | --- | --- | --- | --- |
| dependencies `j`, 7 generations | 10.4 GiB not shared with any other file, 1.4–1.7 GiB each | pointers of 6 scopes, the checkout, one borrowed provider (`a9e7944c`) | only from `bun-cache` or a fleet pack | all current or bound | keep. Published generations are write-once: do not merge them. New ones share from the start (patch `reshare-produced`) |
| dependencies `j`, 6 unfinished | about 11 MiB | nobody | not needed | they are the "six superseded generations" of the online plan; the plan lists them as `unfinished` | the next online clean-up retires them |
| dependencies `bun-cache` | 3.3 GiB (3.25 GiB private) | the next install | **no** | needed to install without a download | keep while offline. Entries no present lock names can go once a download is possible (`bun-cache` purge) |
| dependencies `gradle` | 1.9 GiB (`caches/9.9.4` 940 MiB, `build-cache-1` 541 MiB, `modules-2` 365 MiB) | Android builds; no daemon runs now | `build-cache-1` and `9.9.4` transforms are rebuilt by a build; `modules-2` needs a download | `gradle` is not collected with the dependency generations | candidate: `build-cache-1` (541 MiB, costs a slower next build). Not patched |
| dependencies `python` | 1.2 GiB apparent, about 20 MiB private | workspace and oracle environments | yes | clones of each other (`environments` ↔ `uv-cache`) | keep, removing it frees almost nothing |
| dependencies `remote-execution/blobs` | 489 MiB | remote execution | yes, rebuilt | dry run: 0 blobs removable | keep |
| tools `r` (Rust toolchain home) | 869 MiB | every Cargo build | no | single pinned generation | keep |
| tools `native` (JDK 335, Gradle 147, uv 46, nextest 38, AVD 38, llvm-cov 3 MiB) | 607 MiB | builds and tests | no | one generation of each | keep |
| tools `bun`, `python`, `print` | 59 + 57 + 48 MiB | the running `bun` (lsof) | no | pinned | keep. Nothing in `tools` is superseded: the 512 MiB share cannot be met either |
| products | image `fixed.dmg` 534 MiB allocated (5.5 GiB sparse); below the mount point 23 **empty** folders, 0 B | the image: builds | image content: partly not | the empty folders make every `products` area "not judged", and a real run reports them as failures. Writer: the serve-instance test (`🪪️instance/🧪️tests/🟦️.ts`) claims instances in the **live** workspace while the image is detached (`claimServeInstanceV1` made `…/browser/<mode>/i/<owner>/<variant>` without asking whether the image is attached; `c/aaaa…` and `c/bbbb…` are its cut fixtures) and removes only the variant folders | patch `empty-strays`: the claim refuses below a detached image, the test uses a private workspace, and a real run removes quiet empty folders under the image's exclusive lease. Files are left alone |
| loose `closure-content` | about 1 GiB | graph checks | yes | "access times do not advance", so the quota never tightens it. It already has its own stamp: readers renew the modification time (at most every 10 minutes) | patch `stamped-recency` |
| loose, other quiet areas (`boot-recovery`, `todo-index`, `command-store`, `declared-names` 70 MiB, `typescript-project`, `test-sandbox`) | small | their writers | yes | no stamp of their own | left as they are: a stamp is only worth it where there are bytes |

## Why the generations share nothing

Measured with `T/private-size.py` and `getattrlist`: a file of a generation has its own physical blocks and its own clone id, also where the package cache holds the same file.

- The files carry **whole-second** modification times (55 422 of 55 511), the package cache has milliseconds. A clone keeps the time exactly, so these files were not cloned from the cache: they were written through a medium that keeps seconds (a tar stream, that is a fleet pack restore). This is an inference; the run logs of those days are gone.
- All seven generations were written between 12-15 and 12-21. `📦️dependencies/🫂️reshare` appeared on 12-22 23:39, so none of them went through it.
- On today's code, restore shares (`reshare`) and local adoption clones (`cp -c`). A fresh `bun install` only clones from the package cache. The cache holds one entry **per registry** (`…@@@1` and `…@@192.168.178.70@@@1`) and entries are fetched anew after a purge, so two installs of the same package need not share. Patch `reshare-produced` reshares an installed tree against its donors before exports, ledgers and receipts are written.
- Nothing rewrites files after sealing: the change times of a generation lie in one short burst.
- Not verified: the effect on a real install (no install may run here).

## The access-time probe

`cacheAtimeReliableV1` dates a probe two days back for access **and** modification. APFS only advances an access time that is older than the modification time, so the probe answers "does not advance" here. Its conclusion still holds: after the first read following a write the access time stays, so it cannot tell a used unit from an unused one. A stamp written by the reader is the reliable signal.

## The help of `cache dedupe`

It named `dependency-generations` and "tool installs", which the machine policy does not declare. Patch `dedupe-help-places` fills the list from `dedupe[].id` in the renderer and in both compact catalogues. Design: `REMODEL-PLUGIN-END-TO-END/📓️dedupe-help-declaration-2026-12-21.md`. `first-look.patch` does not touch the catalogue.

## Patches in `ports/gc-eviction/` (check-only by default, `--apply` writes; all five apply together)

| Patch | Effect | Verified |
| --- | --- | --- |
| `stamped-recency` | `closure-content` is tightened to its quota share by its own stamps | budget tests 8 pass; schema and ledger tests pass |
| `empty-strays` | quiet empty folders below a detached mount point are pruned (exclusive image lease, mount table, device check before each removal); the writer refuses a detached image | strays and instance tests 32 pass, 1 skipped (long level); Python oracle; macOS only, a linked mount point is left alone; read by sync-ready |
| `over-share-not-evict` | "over this share" instead of "to evict"; never offers an image below its content | planner tests 17 pass, Python oracle |
| `reshare-produced` | installed trees share with their donors before they are recorded | reshare tests 3 pass; the call in `💾️storage` is only checked by source order, not run |
| `dedupe-help-places` | the help names exactly the declared places | help tests 10 pass; the Rust catalogue test did not run |

## Open

- A floor the pinned content exceeds stays unmeetable. Making the planner treat pinned bytes as blocked needs each owner to report them; not done.
- Whether to drop `gradle/caches/build-cache-1` automatically under pressure is undecided and unpatched.
