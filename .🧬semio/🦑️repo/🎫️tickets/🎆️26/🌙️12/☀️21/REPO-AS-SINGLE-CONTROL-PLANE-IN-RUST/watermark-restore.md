# 🌊️ Disk watermark: what commit 775 took, and what comes back / was Commit 775 nahm und was zurückkommt

> **Outdated figures below:** the "3.6 GB old, unnamed" and the "up to 6.3 GB from converging" are wrong. The dry run of 22 Dec, 16:18 frees nothing: links between generations lead into those folders. Delete nothing by hand; see the correction section.

Read-only git, 22 Dec. Code lives in `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark` (not under `🏃️process/…/🌡️host-capacity`).

## What happened / Was geschah
- `95907161be5` (🚩️775, 17 Dec 04:24) removed the image side of the watermark against `53df9fd9c7c` (17 exports, `floor` and `images` policy). That commit also wrote old contents over other files (`lost-commit-95907161.md`), so **its content alone proves no intention**. What speaks for intention here: ticket texts written around it ("replaced on purpose on 12-16", `OPTIMIZE-WORK-FLEET…/summary.md`). It is not proven by the tree.
- `diskImageGrowthRateV1`, `diskImageFirstV1`, `diskInodeAdmissionV1`, `growthHorizonSeconds` are in no commit as code (`git log --all -S` on the module): 🚩️775 brought only their tests.

## Images or directories? / Abbilder oder Ordner?
**Intended** by the 16 Dec tickets: plain directory partitions with a byte cap, no mounted images. **Real on this Mac: mixed.**
- Directory partitions (`fixed.dir`): `.cache/b/d` (dependencies), `.cache/b/l`, `.cache/b/t`.
- Fixed disk images (`fixed.dmg`): `.cache/b/g`, `.cache/b/o`, `.cache/b/p`, compiler `~/.l/3f08/x/p` and `p-16c1dec9`.
- The "dependencies image with 633 MB free" is a directory partition: its meter (`usage/usage.json`) says 28.56 GB of a 29.18 GB cap.
- Linux and Windows: not checked.

What in the tree contradicts "no images": `💾️storage/🪪️backing` asks ASIF for new fixed images; `🧹️cleanup/🎛️command` creates them with `hdiutil` (`asif-images.md`); `🍎️image/🪜️growth` and `🪫️relief`; the image pool; the ledger's host-kept areas and `--host`; the `images` and `floor` sections of `disk-watermark/🔣️.json` and its schema; `requireRepositoryCompilerCaseV1` still has a branch for the mounted backend. Deciding one state is open and not part of this work.

## Verdict per function / Urteil je Funktion
| Function (red test) | Verdict |
| --- | --- |
| image reclaim, escalation, widen (`image-areas/escalation`, `image-areas` 2nd case) | **not restored**: starts deletion inside images on its own; retire |
| area law per image partition (`image-areas` 1st case) | **kept** as test; the warning names these areas |
| compaction, its futile pause, compact → host handoff (`compact-backoff`, `handoff`) | **unnecessary**: no compaction exists any more; retire. The pause after futile passes lives on for host passes (doubling, `repeat-futile`, stuck) |
| growth-rate look-ahead, floor (`growth-rate`, overlay case of `floor`) | **not restored**: raises the hard mark, so runs wait and reclaims start earlier without real shortage (the 12-04 futile audit); retire |
| early warning for a full store | **restored, report only**: once per worsening in the warden, and at every heavy admission; names store, free bytes, mark, what needs it and one command, en+de; no deletion, growth or wait. Images by `statfs`; directory partitions by their published meter (`watermark-directory-room.py`, waiting for "install captured") |
| inode admission (`inode-admission`) | **restored**: one `statfs`; with enough slots it returns at once; waits only when slots are short and a warden publishes; refuses a clone that does not fit |
| `SEMIO_CHECKOUT_RECLAIM_BACKING` (`🟦️.ts`) | **not restored** (no caller of `collectCheckoutStagesV1`); test retired. The reader and its own test remain, unused |
| trace "futile hard reclaim retries after 15 s" (`🟦️.ts`) | **superseded** by the doubling pause; corpus and Python oracle follow the controller |

## Open / Offen
- Native Rust: `repo capacity status` and the Rust disk admission show no store warning; only the TypeScript warden and TypeScript heavy admission do.
- `floor` section of the watermark policy and several `images` fields have no reader (embedded JSON; a patch for a later turn).
- Lane-clone inode judgement in production used a measure without inode numbers; it now uses the partition measure with inodes.

## Proposal: one intended state / Vorschlag: ein Zielzustand
**Directories with a limit everywhere; an image only where the file system cannot do what a build needs.** One such need is known: the macOS compiler wants a case-sensitive directory (`requireRepositoryCompilerCaseV1`), and APFS volumes are case-insensitive by default.

| system | stores | compiler output |
| --- | --- | --- |
| macOS | directories with a limit | one image (the funded lane) on a case-insensitive volume; a plain directory if the volume is case-sensitive |
| Linux | directories with a limit | directory (ext4, btrfs, xfs are case-sensitive) |
| Windows | directories with a limit | directory (NTFS folds case; the Darwin rule does not apply) — not checked |

A case-sensitive APFS volume with a quota would remove the last image, but creating one changes the system and is the owner's decision.

### Steps on this Mac / Schritte
Sizes are what `du` counts per file. Bun installs by APFS clone, so the free disk gained can be much smaller than the room gained under the limit.

| step | frees | lost |
| --- | --- | --- |
| 1. `repo cache gc --area=dependencies --dry-run`, then without `--dry-run` | 3.6 GB under the limit: the two generations nothing names (`a9e7…`, `ba27…`, earlier root installs; the volume is under 25 % free, so their grace is 0), plus unfinished leftovers | rollback to an earlier root install (rebuild from the Bun cache) |
| 2. `repo dependencies sync`, then step 1 again | up to 6.3 GB: four links still point at 18 Dec copies while the pointers name other copies (check in the dry run that they are released; unverified) | nothing but time |
| 3. only if still short: `repo cache gc --area=bun-cache` | 3.4 GB | every package must be downloaded again |
| 4. images `g` (1.0 GB on disk), `p` (0.27 GB), `o` (0.01 GB), old compiler parent `x/p` (0.04 GB) → directories | about their file size, only after their content is rebuilt or copied | build graph, products and diagnostics held there; no command converts them today (the converting code is not verified) |
| 5. compiler image `x/p-16c1dec9` (7.5 GB on disk) | stays (needed for case sensitivity) | — |

Nothing here was run or deleted.

## What fills the dependencies store / Was den Speicher füllt
Measured read-only on 22 Dec (`du`; meter 26.7 GB at that time, 28.6 GB an hour earlier, limit 29.2 GB).

| part | GB | state |
| --- | --- | --- |
| `m/j/2284…`, `m/j/b2b1…` | 3.4 | current: linked and named by a pointer |
| `m/j/07c2…`, `7af7…`, `9b2b…`, `a86a…` | 6.3 | in use: the checkout's `node_modules` of ♻️mit-bestand, 🎓️teaching, 🏢️semio-tech, 🌎️hub link here (18 Dec) |
| `m/j/1b92…`, `82ef…`, `ec0f…`, `f8ea…` | 6.3 | named by those four scopes' pointers, linked by nothing |
| `m/j/a9e7…`, `ba27…` | 3.6 | old: unnamed, unlinked, no process runs from them |
| `m/bun-cache` (2505 entries) | 3.5 | download cache |
| `m/gradle/caches` | 1.7 | download and build cache |
| `m/python` (environments 0.6, uv cache 0.6) | 1.3 | tools and download cache |
| `m/remote-execution`, `m/generation` (receipts) | 0.8 | worker blobs, records |

The warning's command for this store is `repo cache gc --area=dependencies` (loses nothing downloadable), not `--area=bun-cache` as first written.

## State after "install captured" (22 Dec)
- Applied `watermark-directory-room.py`: the warning now covers directory stores; the dependencies store's command is `repo cache gc --area=dependencies`.
- First run, 31 files: 129 pass, 0 fail. A second run hung in "the reclaim runs as a child process" (timeout at 120 s, `bun` did not exit; that test and its repair belong to ab80760a0d249442b). Third run without it: 128 pass, 0 fail.
- `check-undefined-names.ts`: 35 of 35 files, exit 0.
- **Open:** `💽️disk/🧪️tests/🛟️sparse-discount/🟦️.ts` is still there and red. Verdict retire; the harness refused the agent's removal and leaves it to a person. Left out of the runs above.
- Open: dry run of step 1 after "install done".

## Dry run after "install done" (22 Dec, `SEMIO_REPO_DOWNLOADS=off`, nothing removed) — corrects the inventory above
The collector names **nothing** to retire; all 18 generation folders are kept. No download line in the output. Run log: `.cache/f/runs/20261222T151838733Z-55035-zbmeqm`.
- **`a9e7…` and `ba27…` are not old unused copies.** Links of the four scope copies of 18 Dec lead into `a9e7…`; links of the four pointer-named copies lead into `ba27…` (and `b2b1…` links into `2284…`). Deleting them would have broken all four scopes. The inventory missed this because it did not follow links between generations; the "3.6 GB" of step 1 is withdrawn.
- Also kept for lack of a verified complete newer copy, and the empty unfinished folders still resting.
- Step 2's "up to 6.3 GB" is unproven: releasing a copy does not release its provider while any other copy links into it.
- So in the present state the only command that frees room in this store is `repo cache gc --area=bun-cache` (3.5 GB, downloaded again later). The warning names it again and says so.
