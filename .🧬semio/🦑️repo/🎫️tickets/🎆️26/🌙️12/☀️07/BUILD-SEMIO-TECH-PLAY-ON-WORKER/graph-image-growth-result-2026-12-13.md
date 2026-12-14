# Graph Image Growth Result

The fresh Play attempt `20261213T172324842Z-30136-vmtxia` ended with native and supervisor exit 1 during graph planning. Its top-level error named the leases image while reporting most of that image free. Separately, the underlying Graph worker reported repeated refusals to write owner checkpoints at 3,220,176,896 filesystem bytes, with less free space than the checkpoint reserve alone. The mount had 78 MiB free after the run. The published Graph policy declares a 6 GiB image. No Play cohort was published by the failed attempt.

The repo-owned Graph grow target ran after the Graph lease inspection showed no holders or waiters. It used the authenticated no-retirement in-place grow port, returned `outcome: grown` and exited 0 in `20261213T193635979Z-75185-w0wzi5`. The Graph filesystem now reports 6,441,402,368 bytes and 3.1 GiB free. The before and after Graph charge receipt SHA-256 both read `38a8ccba2cc70c4fc7a2a200060de43c786318f5c0a582e5ee6d316203efbc7c`; the normal owning opener can re-quote that allocation after growth. Products and the recovered Ajv dependency remained present.

The maintenance target ran on live source after its optional source capture reported a missing module-change export. The operation held issued Original authority and completed through the authentic grow target. That source-capture regression is separate from the successful physical growth. The next Play launch was configured to reuse its verified immutable `22389d8a40b9` snapshot, which contains restored files that continued to change on the live replica.

The two independent sleep assertions were present immediately before image growth and again at the retry. No sleep guard or replica process was signalled.

Play retry `20261213T193759249Z-76192-6bnn4b`, supervisor attempt `e7681579073e41b9b62fcfb32a090e15`, explicitly confirmed reuse of `sha256:22389d8a40b9388d2a963a3445589b5bad4ed2ddcdd6005bc709cb9878ce8c0d`. At 11:42 Pacific the Graph receipt and journal both showed the same allocation `e838596ca79fa67a41914b57ebbb7fee` re-quoted to 6,441,402,368 bytes. The resized image remained mounted with about 3 GiB free.

At 11:47 Pacific the actual Play slice worker had written seven owner checkpoints with zero declines or losses in its current worker log. The image contained 3.4 GiB and still had 2.6 GiB free. This verifies that the repaired image can retain work that the prior run explicitly declined for lack of disk headroom.
