# Fixed build root and lane for installs (turn: directly after turn 3)

## Cause (from the code)

Two independent reasons make every changed tree a full build:

1. **Lane.** `compilerProductKeyV1` hashes `sourceCutDigest` and `sourceRoot` (`…/💾️storage/🔒️enforcement/🏗️compiler/🎯️product/🟦️.ts`). Each capture is a new product lane (`product.json` differs in `qa26f28`, `qb08b8a`, `q9f57ee`).
2. **Path.** 597 of 608 local units record absolute source paths below `c/<digest>/`; `copy-freshness` removes their fingerprints when the root is gone.

## Design

`c/<digest>/` stays the immutable record. Compiled is one **build root** `c/000000000000/`, materialised from that record.

| Step | What |
| --- | --- |
| lease | exclusive `checkout-build-root`, held from the first write until staging is done |
| invalidate | remove `.snapshot.json`, `.snapshot.rows` and the stamp file `../.build-root.json` |
| apply | remove what the record does not list; keep a file whose stamp (size, mtime, ctime, inode) is unchanged and whose digest is the listed one; without stamps hash it; else clone/copy from the record (temp + rename) |
| seal | copy rows and receipt of the record |
| verify | existing `verifyCheckoutSnapshotV1(root,{strictLinks})`: digest equal, nothing extra ("before") |
| build | check, release build from the build root |
| verify | existing `beforeCommit` verification, now on the build root ("after") |

- Crash in the middle: no receipt, so nothing accepts the root; the next run has no stamps, hashes everything present and repairs it.
- Receipt, green contracts and recovery keep naming the digest and use the immutable record.
- Product key: with the build root, the digest is left out; `sourceRoot` stays (stable), so one lane.
- Name `000000000000`: the compiler wrapper recognises `c/<12 hex>`; three checks learn that this one name is not digest-derived, pruning skips it.

## Why not a4e16's lane

It advances from the **live checkout** (journal and walk), with the closure rule as content set, and is not compiled yet. An install must build one already recorded capture. Reused instead: the checkout snapshot's own rows, receipt, verification and leases. Nothing new records state. When a4e16's turn is green, its clone primitive can replace the per-file copy.

## Late failure repeatable

The built pair and its facts stay in `<state>/release-built-<digest>/` until staging succeeded. A second run with the same digest and matching binary digests skips check and build. A repaired script changes the digest: then the fixed lane makes the build small.

## TypeScript start

One walk for all seven entry points; wait boundedly for a running promotion and take its result; the retry message names the real exit reason. (Separate patch, after the build-root patch.)

## Cases and measurement

Shared cases `checkout-snapshot/🪞️build-root/🧪️tests/🔣️.json` (first apply, no change, leaf change, removal, mode change, foreign write, crash, two holders). Measurement on a three-crate workspace in scratch: units rebuilt after no change, leaf change, base change; old way (new root and target) against build root.

## State (22 Dec, after first round)

**In the tree** (created before the coordinator's stop on writes under `🧰️framework`; nothing imports them): `checkout-snapshot/🪞️build-root/` (module, `🩹️apply` with 10 shared cases and a Python oracle, schema, name). `bun test`: 10 pass, 0 fail.

**Patches, applied to the live tree on 22 December (turn.patch in turn 1 step A, step-b-rust.patch in turn 1c), not installed yet; the rest of this paragraph is the state before that** (`git apply --check` passes): `build-root-wiring.patch` (three name checks and pruning, lane key, release builds in the root), `promotion-busy.patch`. Generator: `build-root.py`. Not typechecked and not run wired.

### Modification times

Everything written, and every directory whose entries changed, gets a time later than any earlier write or build; the floor is kept outside the tree and written before the first change, also against a clock set back. A run after a crash re-times all directories. Cases: revert, same size and time, clock back, removed, added path, file to directory, foreign write, crash between copy and state.

### Measurement (`measure.ts`, three crates, pinned nightly, checksum freshness, release)

| change | new root and lane per capture | build root | equals a clean build of the root |
| --- | --- | --- | --- |
| first | 3 units | 3 | yes |
| no change | 3 | 0 | yes |
| leaf change | 3 | 1 | yes |
| base change, same size | 3 | 3 | yes |
| revert of base | 3 | 3 | yes |
| `include_str!` input | 3 | 2 | yes |
| file added to a `rerun-if-changed` directory | 3 | 1 | yes |
| file removed from it | 3 | 1 | yes |

"Equals" is byte for byte (SHA-256 of the binary), incremental build against an empty target, both from the build root. A binary from `c/<digest>/` is not comparable: its paths differ.

Found by the measurement: without the pruning change the next capture removes the build root (it looks like the oldest snapshot). The patch skips it.

### Disk

One product lane (about 2.4 GB) instead of a new one per install. The lanes left by today's installs (`qa26f28`, `q9f57ee`, `qb08b8a`, about 7 GB) are product lanes: retained 12 h after last use, then ordinary victims of the existing pool trim. Nothing is deleted by hand. The build root shares blocks with its capture where the volume clones.

## Turn patch (directly after "install done" and round 0)

`turn.patch` = the patches below in this order (they build on each other); `python3 <this folder>/build-root.py <this folder>`, run from the repository root, regenerates them. `git apply --check turn.patch` passes on the tree of 22 Dec. **Nothing is typechecked or run.**

| patch | what | case |
| --- | --- | --- |
| build-root-wiring | name checks, pruning, lane key, release builds in the fixed root | build root cases, measurement |
| promotion-busy, -test | a direct install waits for a running promotion | "live source waits for a busy promotion too" (two calls, exit 75) |
| seal-valid | a seal captured for the running command stays exact; no live look after the capture | `run-seal.json`, one corrected case in `✅️verified-capture` |
| current-capture | (1) a saved or briefly missing file is read again; (2) a group that is whole for this run clears an older error; (3) the refusal names the file; (5) bytes parsed by one entry are not parsed again | `current-capture.test.ts`, `old-error.test.ts` |
| one-walk | segmented entries share directories, listings and kinds | existing `segment.test.ts` |
| resume-build | a finished build is kept until staged and only the later steps repeat | `📦️release/🔁️resume/🧪️tests` |
| retry-reason | (4) outcome key and the child's own refusal line | Rust unit case `the_cause_of_a_repeat_is_what_the_child_said` |

### Why attempts 2 and 3 failed (runs 135527639Z, 140416953Z)

Read from the code, not reproduced: a group promotion reads through one read session and marks a file that moved as stale; the check after the capture then finds the tree drifted and blocks with `(capture):0:0`. `seal-valid` removes that check. The first error stayed because `promotionAccepted` and `failedReason` were never cleared by the later promotion; `current-capture` clears them when door and kernels are sealed for this run.

### What stays refused, and each test judged by it

Refused: a build from a mixed state (files from two moments). Not refused: a tree that moved after the capture was complete, or a file that could be read again until it was stable. A capture is complete when one pass finds every file equal to its captured bytes.

Two faults in the first version of the turn patch, both against this rule, are corrected in it:

- It accepted a current capture after three rounds although files still differed. Removed. A file that never settles is refused and named.
- A shared read generation was not verified at all (only the removed post-capture check refused it), so two moments could be sealed. A current capture is now verified and re-read like any other, and a recapture reads outside the cached generation (the cache never revalidates).
- A path recorded absent that exists at the last round now keeps a current capture refused.

| test | before | after | reason |
| --- | --- | --- | --- |
| `✅️verified-capture` "one exact capture serves every current command" | the drifted command's clock (+10 s) is before the first capture (+50 s) | +100 s | a command that began before a capture may take it; the case means a later command |
| `busy-promotion.json` "live source" | one call | two calls, waits; exit 75 still | a busy promotion is waited for, not refused at once |
| `exact-source.json` | refuses drift | unchanged | no command bound is passed, so drift still refuses |
| `⏱️bounded-wait`, `🛫️single-flight` | `busy` for a current command | unchanged | nothing sealed for that command exists |
| `🗂️store` shared generation stale stamp | stale stamp | unchanged | not a current capture |

New cases: a tree whose imports change after every walk is refused and names the file; a shared generation seals only bytes that match the tree after the reads; an error of a promotion is gone once the run holds the sealed group, and stays when nothing was sealed.

### Open

- The absent-path refusal has no case of its own.
- (5): the four minutes are seven promotions of 10 to 57 s each. Shared parsing and the shared walk cut repeated work; how much is unmeasured, and there is no proof of a target.
- The table above is judged by reading; none of it has run. A test that still fails in the round is judged by the same rule and recorded here.
- retry-reason needs the outcome crate wired (`command-contract/wire-crate.py`, turn 1b) before a `--locked` build.

Round: `bun test` on `🪞️build-root`, `🏛️sealed`, `📦️release/🔁️resume`, `copy-freshness`; `ntc.sh` `repo-cli-build-request`; typecheck of the touched TypeScript.

## Measurement after the round

Two installs in a row, output in `🗑️generated/`: unchanged tree, then one changed leaf crate, both after a first install with the patch (which is a full build in a new lane and is not counted). Per step: promotions, capture, "Build root ... written/removed/unchanged", compiled units, check, build, staging, total. aff713's name check goes into the same table.

Name check (aff713): 90 s CPU today (189 s wall at load 35). With `ports/names-check/incremental.patch`, a repeated install with no change starts no worker; goal under 5 s, not measured.

## Per-pass units from incoming-merge: dropped for installs (22 Dec)

- A normal install runs no component pass. The only caller of `runNativeBuildDriverV1` is the plugin component build (`🔌️plugin/🏗️build/🧩️driver-stages`). `🗑️generated/install.log`, `install-1.log`, `install-2.log`: 0 "unit(s) processed", 0 storage-gate or storage-wait lines. So passes: 0; disk and memory reserved for passes: 0; waiting caused: 0. The "[native-build] compiler jobs" and "not charged again" lines there come from job booking and host capacity.
- Plugin builds, from the code: a first attempt does not charge pass 1's outputs again. Predictions are disjoint per lane (`componentBatchesV1` with `batchAdditionsV1`), and the gate compares real free space with the pass's own additions plus what running passes still have to write. A retry in the same process already credits finished units through `options.retained.ledger`, merged when an attempt ends.
- What the hunk would add is credit inside one attempt for outputs already present for a later pass (same unit key in two lanes, or restored before the pass starts). Not measured: there is no plugin build record in this ticket's install logs. No port written.

### Step A (22 Dec)

Two trampoline tests timed out: "promotes with the wait demand and refuses (exit 75)" and "never adopts the stale partition pin". Their promoter answered `busy` for ever, and a direct install now waits for a running promotion (cancellable, the task's requirement) where it exited 75 at once. Each entry now answers `busy` once and `blocked` after it: the command waits one round and still refuses with 75, with the same demand and pin assertions. This changes waiting, not what a moving tree may build.

## What the first fixed-folder install leaves superfluous (22 Dec, 17:45, read-only; nothing deleted)

Sizes are `du` (bytes on the host or inside the image); `lane.size` reports more.

- Compiler lanes in `~/.l/3f08/x/p-16c1dec9/m/u/l`: `q7e2d02`, `qb08b8a`, `qa26f28`, `q9f57ee` (repo-cli, about 1.35 GiB each, 5.2 GiB together) and `pab89de` (manifest path under `c/95b685fb3e4c`, 0.7 GiB). Each is keyed by a per-capture source root (`c/63efe406c278`, `c/b9da427fb728`, `c/8e66e2c29df9`, `c/95b685fb3e4c`), which the fixed folder never uses again. Each lane has a `seed` folder: whether the new lane seeds from a sibling was not checked, so remove them after the first install, not before.
- Staged tree `~/.l/3f08/c/95b685fb3e4c` (2.3 GiB): its only holder record names a dead process (8544). The next capture prunes it itself, because free space is under the 20 GiB floor of the capture policy. The capture that the install takes, and `c/000000000000`, take its place.
- Not superseded: `.cache/b/d` (27 GB image) holds dependency generations (`m/j`, about 20 GiB), bun, Gradle and Python caches. No compiler lane lives there, so the fixed folder changes nothing in it. The stage lanes `~/.l/3f08/s/{main,repo,repo-2,repo-3}` (about 19 GiB) are not superseded either.

`repo cache gc --dry-run` lists none of the superseded lanes or the staged tree: "lanes: would remove 0 of 5; 5 kept" (product lanes are retained 12 h after last use, `retainMilliseconds`; only free-space pressure sheds them earlier), and captures are report-only for the collector (`🔣️policy.json` `captures`). It would remove 51 stale unit hashes of `pab89de` (26 MiB) and 3 superseded published outputs (256 MiB). It keeps every dependency generation ("current" or "no complete newer copy is verified"), although it counts 25 GiB of that image as over quota.
