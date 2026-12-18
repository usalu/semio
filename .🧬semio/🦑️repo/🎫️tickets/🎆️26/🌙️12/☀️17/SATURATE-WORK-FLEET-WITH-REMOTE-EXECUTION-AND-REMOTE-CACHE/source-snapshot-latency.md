# Source snapshot latency on a busy coordinator (g1-server, 2026-12-18)

Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` (B) unless noted. Scratch scripts (inputs only, outputs deleted): `🗑️generated/snap/` (`capture-harness.ts`, `run-harness.sh`, `measure.sh`, `bench.ts`, `verify.ts`, `fsm.ts`, `fsm-watch.ts`, `suite.sh`). Predecessor: `sealed-promotion-latency.md` (section 5 is this task).

## 1. Profile of the capture (what the 40 to 100 s were)

Machine: 10 cores, load 45 to 73. CPU seconds are load independent, wall is not. Source of the rows: `SEMIO_REPO_PROFILE=1 repo typecheck --local <1 file>` (the real command, pid 85827, load about 60) and `/usr/bin/time -l` around single steps (`bench.ts`).

| Step of one command | Wall (load 60) | CPU-s | Per |
|---|---|---|---|
| `snapshot.native-enumeration`: stat walk of the whole closure (207 k files in 164 k directories, `getattrlistbulk`) | 28.8 s | **22.7** (3.5 user, 19.3 sys) | every advance, every command |
| `snapshot.lane.link`: rebuild of `node_modules` (root 813 links, 4 more folders with 744 to 779 links each, `realpath` + `symlink` + rename + remove old) | 24.7 s (nested 21.5, root 2.9) | **5.6** (sys) | every command |
| module-cut settle (module files of the build library: 1 777 files read and tokenized, live `stat` of every module folder, Cargo TOML parse) | about 24 s (the unprofiled gap before `snapshot.cut.native-selection`) | **2.1** | every command |
| `snapshot.closure.roots` (Cargo and lock manifests of every top folder read again) | 2.7 s | 0.3 | every advance |
| 60 MB manifest: load, write, native digest, lane manifest load | 1.4 + 1.6 + 1.6 + 2.1 s | about 2.0 | every advance that changed something, plus the lane |
| copy of the files that changed (5 files, "5 copied, 0 removed, 2 rounds") | negligible | negligible | |
| hash (native digests of the 5 files) | negligible | negligible | |

Capture notice of the run: `207124 files (5 copied, 0 removed, 2 rounds, 79.94 s)`; the child started about 108 s after the process. A second sample (`measure.sh before-2`, load 73): 137.7 s from start to "reading imports". A third run (harness, load 66) waited 116 s in `base-queue` / `base-readers` and then gave up (`snapshot-base-lock-busy`: the command runs on the live tree).

Per command: about 33 CPU-s (0.7 core for a minute at a normal share of 15 % at load 60), before the real work starts.

### Why the whole tree for a one-file command

It was not the capture (copy, hash) that cost: copy and hash were already incremental and tiny (5 files; clone-on-write for the lane exists: `snapshotCloneTreeV1`, `COPYFILE_FICLONE`; one persistent cut `main` per machine already is the content-addressed, shared base; lanes pin a generation of it). The cost was **verification of the whole closure on every command**, plus two whole-closure side jobs per command:

1. **R1, the witness walk.** `snapshotAdvanceV1` round 1 stat-walked all 207 k files of the closure to check the replica journal ("`witnessed`"), for every command. The journal is not prompt (receipts show `lagSeconds 101`, `missed 379`, `pending 3199`), so the walk was the exactness guarantee and its cost followed the size of the checkout, not the change. All commands advance the one base under one lease, so they queued behind each other (`base-queue`), each paying 22 CPU-s: N commands = N x walk, serial.
2. **R2, the lane link.** `landLinkWorkspaceV1` rebuilt about 5 000 symlinks of `node_modules` for every command, although the dependency generation had not moved. It also ran inside the registration of the lane as a reader of the base, so the next advance waited for it (`base-readers`, "Waiting for 2 commands that still copy their lane", 25 s and more in the log).
3. **R3, the module-cut settle.** Read and tokenized the 1 777 module files of the cut on every command (to prove no import is missing), although the lane files had not changed.
4. **R4, derived roots not registered as effective.** The limits derived from the saved state (`{...declared, roots}`) were a new object, so `inventoryRequestV1` re-read the Cargo and lock manifests of every top folder (2.7 s) at every listing.
5. Not a cause but seen: the first capture of a machine (cold base) cost 555 s wall, 39 user + 425 sys CPU-s, and a cold lane is cloned whole in 24 s; both once.

"Capture only the closure the command needs" (inputs from the graph) was not needed: the lane is a COW clone of the base, so a smaller closure would save no copy, and the checks that cost (R1 to R3) are not per-file-needed but per-tree.

## 2. Changes

Schema-first, no compatibility layers. Policy and schema are extended (`🔣️.json`, `🧬️schema/🔣️.json`, all under B/📸️snapshot): `feed` {`kind` (`git-fsmonitor`|`off`), `socket`, `timeoutMilliseconds`, `maximumBytes`}; receipt field `witness` (`feed`|`scan`).

1. **Change feed instead of the scan** (new `📡️feed/🟦️.ts`, `📡️feed/🧭️expand/🟦️.ts`; `⏩️advance/🟦️.ts`). The checkout's own file system monitor daemon (`git fsmonitor--daemon`, already running here, `core.fsmonitor=true`) is asked over its socket for the paths changed since a token (`snapshotFeedAskV1`, pkt-line request, 6 to 150 ms). The daemon settles a cookie file first, so every write that finished before the question is in the answer: it is a witness with a barrier, not a hint. The token of the last answer is saved in the state of the persistent snapshot (`feed`); the answer is expanded to the files whose identity must be compared (`snapshotFeedExpandV1`: file paths; a directory that is gone names every held file below it; a changed directory names its files and, when the snapshot holds nothing below it (a directory moved in, whose children the system does not name), its whole tree), each is stat-compared with the manifest, and only differences enter the batch. When the answer is trivial (new daemon epoch, token unknown), absent (no daemon, other platform, oversize, timeout) or `fresh` was asked, the advance scans exactly as before (`witness: "scan"`), so exactness is never traded; the periodic full verification (`fullVerifySeconds`) is replaced by the feed while it vouches. `snapshotLimitsWithRootsV1` registers the state-derived roots as effective (R4).
2. **Dependencies are bound once per fact set** (`🚉️land/🪟️overlay/🟦️.ts`, `⏩️advance/🟦️.ts`). `landBindDependenciesV1` traces the workspace offsets its links resolved to; a stamp (`<lane>.linked.json`, `landDependencyStampV1`) hashes the identity of the live and lane `node_modules` of every folder plus whether the lane holds each offset; `snapshotLinkLaneV1` skips the binding when today's hash equals the stamp. Any moved fact (new generation, lane without dependencies, lane gained a workspace folder, folder with links of its own) binds again. `repo land` overlays keep their behavior (no `bindings` argument).
3. **Readers leave before the link** (`⏩️advance/🟦️.ts`). The lane manifest is pinned as `<lane>.manifest.json.pinning` while the lane is a reader of the base, the reader is released (`copied` hook), the link runs, then the pin is renamed into place and the lane marked. An interrupted link still leaves the lane unsealed (existing law), and an advance never waits for a link.
4. **Module-cut settle remembers** (`🧱️module-cut/🟦️.ts`, `🟦️.ts`). Per lane `<lane>.imports.json` holds, per module file, the identity of the lane file (size, mtimeNs, inode) and its relative specifiers; only files whose identity moved are read and tokenized; existence of targets is still checked live. The settle is now a profile phase `snapshot.module-cut.settle`.
5. Prune lists (`🪨️lane-store/🟦️.ts`, `🧹️lanes/🟦️.ts`) know `linked.json`, `imports.json` and `manifest.json.pinning`.

Files: `📸️snapshot/🔣️.json`, `🧬️schema/🔣️.json`, `🟦️.ts`, `⏩️advance/🟦️.ts`, `📡️feed/🟦️.ts` (new), `📡️feed/🧭️expand/🟦️.ts` (new), `🧱️module-cut/🟦️.ts`, `🪨️lane-store/🟦️.ts`, `🧹️lanes/🟦️.ts`, `🚉️land/🪟️overlay/🟦️.ts`.

## 3. Tests

Language-agnostic JSON cases with an independent oracle, and the third-party implementation (git's own daemon) as the reference for the feed.

| Test | What it proves | Result |
|---|---|---|
| `📸️snapshot/📡️feed/🧪️tests/🟦️.test.ts`, `decode.json` (17 answers as hex), `expand.json` (15 cases), `🐍️.py` | answers decode like an independent Python pkt-line decoder; torn answers (no flush, short packet, trailing bytes, empty token, newline in a path) are refused; expansion equals an independent Python model case by case (incl. directory moved in, gone, replaced by a file, outside the closure, unclean paths, more than 16 directories) | 5 pass |
| same file, real daemon | in a temporary git repo with a real `git fsmonitor--daemon`: edit in place, new file and folder, delete, rename, chmod, folder renamed inside the tree, **folder moved in from outside (children not named by the system)**, folder removed, burst of 40 writes, each followed at once by the question (no pause): every file whose sha256 or mode differs between before and after (`🐍️tree.py`, third party listing) is named; quiet tree answers empty; unknown token answers trivial | pass (9 steps) |
| same file, fake socket server | request bytes, silent daemon times out, oversize answer refused, cancel ends at once, absent socket and NUL in the token answer nothing | pass |
| `⏩️advance/🧪️tests/📡️feed.test.ts` | with a feed there is no scan (a live change the feed does not name is not seen until named), tokens travel advance to advance (`"", t1, t2, t3`), the digest equals a fresh full capture of the same tree, trivial or missing answers scan and keep or drop the token, a valid feed replaces the 30 min verification while a blind one still forces it, state-derived roots are effective | 5 pass |
| `⏩️advance/🧪️tests/🧷️linked.test.ts`, `🚉️land/🪟️overlay/🧪️tests/🧷️stamp.test.ts` | a lane is bound once and again after a new generation, a removed lane `node_modules`, a gained workspace folder, a folder with own links; torn, foreign, other-version stamps are never current | 2 + 3 pass |
| `⏩️advance/🧪️tests/🪟️release.test.ts` | the lane is a reader during the clone (1) and not during the link (0) | pass |
| `🧱️module-cut/🧪️tests/🧠️memo.test.ts`, `memo.json`, `🧠️memo.py` | unresolved imports equal an independent pattern oracle with and without a memo; unchanged identity is not read again (unreadable file keeps its row), changed file is read again, lost files are forgotten; memo file round trip, torn files are empty | 3 pass |
| existing, green with the change | `⏩️advance/🧪️tests/🟦️.ts` 52 (the test `ports` helper got `feed: async () => undefined`: tests must not depend on a daemon, and a real socket wait starves the `sleep: async () => {}` ports), `🧪️tests/🟦️.ts` 50, `🧱️module-cut` 9, terminal 9, graph-identity 8, overlay 3 | pass |

Not green and not caused by this work: `⏩️advance/🧪️tests/empty-directories.test.ts` fails identically with the `HEAD` copy of `⏩️advance/🟦️.ts` (checked in a scratch copy, deleted): the journal-named empty folder is not removed. `repo typecheck --local` of the changed files reported one error in my test (fixed: cast in `📡️feed/🧪️tests/🟦️.test.ts`) and 6 in other lanes' files (`host-capacity/disk-recovery`, `sealed/promotion`, `cache-gc`, `📸️snapshot/🧪️tests/🟦️.ts(369)` unchanged by me); a re-run of the fixed test file passed (`typecheck: passed, 1 files, 0 errors`, 31.96 s). That re-run also showed the broken-tree effect of section 5: its snapshot could not be sealed after 134 s (missing Cargo workspace member of another lane) and the command ran on the live tree.

## 4. Measurements on g1-server

All "after" rows run the promoted code (the sealed implementation picked the change up within minutes: the first real command after the edit already printed `snapshot.feed.ask`).

| Measure | Before | After |
|---|---|---|
| `repo typecheck --local <1 file>`, process start to "typecheck: reading imports" (real command) | 137.7 s (load 73); about 108 s to the child (load 60, run 1) | **21.0 s** (load 59, `after-1`); capture itself 8.28 s |
| time in the snapshot part of that real command | 79.94 s capture + about 24 s settle | 8.3 s capture (`base.advance` 5.9: feed 0.03, load 1.0, expand 0.4, write 0.7, digest 0.7; `lane.refresh` 2.4; link 0.03) + 2.9 s settle |
| CPU-s per command, same harness, same minutes (load about 50), 3 runs in a row: (a) feed off and stamp and memo deleted = old behavior | (a) 18.4 CPU-s (4.1 user, 14.3 sys), 25.2 s wall | (b) feed answered trivial, so a scan: 15.9 CPU-s, 12.0 s; **(c) feed valid: 2.3 CPU-s (1.0 user, 1.3 sys), 11.8 s** |
| same harness, feed valid, other runs | n/a | 2.1 CPU-s, 10.2 s; 2.5 CPU-s, 9.5 s (a directory with files removed) |
| CPU-s of the separately measured old pieces (`bench.ts`) | walk 22.7 + link 5.6 + settle 2.1 + manifests about 2 = about 32 | feed 0 + link 0 + settle not measured alone (the whole harness run is 2.1 to 2.5) |
| N commands queued behind one advance (calculated, not measured) | N x 22 CPU-s of walk, serial under the base lease | one advance of about 2 CPU-s; the others share its generation (existing shared-generation rule) |

Harness (`capture-harness.ts`): the real door (`snapshotDoorV1`) with the real admission, a separate base (`SEMIO_LAND_CACHE=/Users/ueli/.l-bench`, deleted after) so the old sealed code of other commands cannot drop the token. Wall time still depends on load; CPU does not. The remaining wall at load 50 to 60 is: process and admission about 2 to 4 s, base advance 1.7 to 5.9 s, lane refresh 1.3 to 5.2 s, settle 1.7 to 3.1 s (each 5 to 6 times its CPU).

Correctness checks on the real tree (`verify.ts`, probe folder created and deleted in `🧰️framework/🧪️feed-probe-ticket`, gone): after a feed advance the base manifest had 0 differences from a fresh scan 70 s later; a created folder with two files, an edit, a rename, and a removal of the folder were all followed (feed valid: 9.5 s).

Daemon behavior seen: the daemon epoch (first number of the token) changed 4 times in 16 minutes and about every 30 to 60 s during the seed (425 sys CPU-s of copying), and not once in 7 minutes at load 45 to 60 afterwards (42 polls at 10 s, 3 trivial, all at the start).

## 5. Residual risks and not done

- **Epoch changes cost a scan.** After a daemon resync (dropped events under heavy I/O) the first command scans (22 CPU-s, 10 to 40 s wall) and re-arms the token; the lease queue makes the others wait for that one scan, not repeat it. Bursts of heavy I/O make that frequent; a quiet machine does not. The sound next step on macOS is replaying the persistent FSEvents history from a saved event id (native helper), which survives daemon epochs; not done.
- **Machines without a running daemon** (it starts with the first `git status` under `core.fsmonitor=true`; `.git` is per machine and never shared), Linux/devcontainer and Windows (no `git fsmonitor--daemon` or another socket) keep the exact scan on every command: no regression, no gain. A setup or doctor step that starts the daemon (`git fsmonitor--daemon start`) is the cheap rollout; not done (machine configuration).
- The feed is a witness on the same machine only; a stale or wrong socket can omit a change (it cannot invent one); the end-of-command verdict (`valid`/`void`) still judges the used files against the live tree.
- **Link stamp** assumes a dependency generation is immutable once installed (identity of the generation folder is hashed, not each `@scope` folder); the lane `node_modules` identity is part of the hash, so anything written into it binds again.
- **Settle memo** trusts (size, mtimeNs, inode) of the lane file; lane files change by atomic rename, so an unchanged triple means unchanged content.
- **A broken shared tree still blocks every command.** During verification someone's in-flight edit left a Cargo workspace member missing (`…/🏭️reserved/📦️packages/🦀️rust`): `settleModuleCutV1` then waited 122 s and refused for every command, also a TypeScript-only one, and the 4 generated outputs could not be refreshed. Scoping the Cargo member check to commands that read Cargo manifests is a policy decision I did not take (the graph read also needs them).
- **Still per advance:** the 60 MB manifest is parsed twice (base advance, lane refresh), rewritten and digested when anything changed (about 1.5 to 2 CPU-s); a packed table for the lane refresh and an append-only delta with an incremental digest would remove it. Process boot and admission 2 to 4 s. A cold lane is cloned whole (24 s), the cold base seed is 555 s once per machine (a donor clone like `snapshotSeedV1` for lanes would make it 24 s).
- Transitional: until a machine runs the promoted code, its older commands that write the state drop the `feed` token, so the next advance scans once.
- The ticket was not opened or closed by me (folder given by the caller). `AGENTS.md`, offload admission, install build and disk reclamation untouched.
