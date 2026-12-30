# 🫗️ How large the `dependencies` partition is born (28 December 2026)

Stage `~/.local/share/semio/dependencies-size-stage`. Follows `asif-dependencies.md` (ASIF stays parked).

## Content (measured on the hub, folder kind, 28 December, sum of file blocks per named folder)

| Place in `.cache/b/d/m` | MiB | Kind |
| --- | --- | --- |
| `j/` six installed generations (1,424 to 1,725 each) | 9,219 | necessary |
| `bun-cache` | 3,532 | needed to install, kept afterwards |
| `python` (`environments` 630, `uv-cache` 589, oracle 7) | 1,226 | environments necessary, cache kept |
| `generation` (receipts, ledgers) | 257 | necessary |
| `remote-execution/blobs` | 5,175 | runtime cache, merely kept |

First four rows: 14,234 MiB, the 14.9 GB of 27 December. The usage record said 28,847 MiB at 14:40 (merely kept and in-flight content included). No Cargo registry lives here (`~/.cargo` and the `rust` partition hold it). Blocks shared by clones count once per file, so a volume holds this in no more (inferred).

## Why 27,890 MiB

`needBytes` is room, not content: budget table of `🚦️concurrent` (package cache 4 GiB, python 2.5 GiB, scratch, 6 + 2 building generations of 1.5 GiB, 15 %) = 22,080 MiB, plus the remote-execution work area 5,632 MiB. The install itself refuses a declared capacity below 22,080 MiB (`budgetTooSmall`), and `hdiutil` cannot create an image above the free space.

## Choice

A smaller image does not work on such a host: below 22,080 MiB the install refuses it, and nothing connected grows an image (`growNativeImageV1` has no caller; only `repo doctor`'s Rust grow pass, which the host must have room for). So:

1. **Room and demand are separate.** `needBytes` stays (capacity, install check, doctor). New `contentBytes.darwin` 15,372,685,312 (the schema's measured generations + package cache + python) and `contentHeadroomPercent` 15: the host must have **16,860 MiB + 64 MiB**.
2. Host holds the image (27,890 MiB free): image as before.
3. Host holds only the content: **folder kind** with the whole room as counted capacity, with a notice in English and German. It is the only kind whose limit may exceed the free space, and it grows (`growJavascriptDependencyImageV1` works for folders only).
4. Less: refused, "needs 16924 MiB".
5. A demanded `kernel-quota` or `mounted-image` selection is never traded: refused with 27,890.

Born partitions are never asked (receipt pins the size). A reset removes the partition, so its rebirth follows the same rule. Linux and Windows have no measurement and no image: unchanged. No new native binary.

## Guarantee lost in the folder kind (needs the main session's yes)

- The volume no longer stops a writer. The limit is counted by the tool; `bun` or `uv` writing directly can pass it until the host disk is full.
- The counted limit (27,826 MiB) is above the free space of the host, so on a small host it protects nothing: `ENOSPC` of the host is the real limit, and the host floor is not defended against these writes.
- The partition stays a folder after space returns, until a reset.

## Not covered

- After a lock change a second set of generations (about 9 GiB by blocks) may not fit a 19 GiB host; admission collects superseded ones first.
- The figure is a dated measurement; content growth beyond 15 % does not raise the demand by itself (a test ties it to the budget table).
- The dependency-plan publication opens storage without `openRepositoryCachePartitionV1`; for an unborn partition it would still size an image (unchanged).

## Stale "needs 27890 MiB" (owner `worker-readiness`, not edited)

It does block: `readyStageImageNeedV1` keeps the recorded figure while the failed stage's inputs are unchanged, and a disk-short stage never runs to replace it. `policy.json` is not an input of the `dependencies` or `tools` stage. Needed, in `🚦️ready`:

1. `🧬️schema/🔣️.json` `imageNeedPattern`: `The \"([a-z0-9-]+)\" cache image needs ([0-9]+) MiB but the host volume has only ([0-9]+) MiB free`
2. `🟦️.ts`: import `repositoryImageDemandMegabytesV1` (budget `🟦️.ts`, in this stage) and end `readyImageNeedMegabytesV1` with
   `const found=…exec(fault),need=found===null?NaN:Number(found[2]);if(!Number.isSafeInteger(need)||need<=0)return null;const demand=repositoryImageDemandMegabytesV1(found![1]!);return demand===null?need:Math.min(need,demand);`
3. `🧪️tests/💽️disk-recovery/image-need.test.ts`: the Python oracle reads group 2; add a row where a recorded 27890 for `dependencies` becomes 16924 on macOS.

Land after this stage.

## The conditions (29 December, in the stage)

1. **Host room** (`🛡️host-room`): before each generation install and each Python sync into a folder partition the host must keep, after the need of that write, `admission.hostEmergencyBytes` of the disk watermark (4,096 MiB) free. The refusal names need, free space and reserve. (Replaces the host floor, decided by the main session: the floor would have refused g1-m16 for good.)
2. **Kind:** `repo cache status` marks the partition "directory (folder: its limit is counted, not enforced by a volume)". For `partitions.json` (owner of `👷️worker-status`): add `kind: "image"|"folder"` per partition row, from the backing file `fixed.dmg`/`fixed.dir`.
3. **Unprotected:** the check runs before a write starts. A running `bun` or `uv`, the remote-execution work and any program writing into the folder are not stopped.
