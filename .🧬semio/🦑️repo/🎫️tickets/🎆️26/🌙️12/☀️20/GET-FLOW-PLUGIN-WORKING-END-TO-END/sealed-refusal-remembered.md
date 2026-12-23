# Repo tool: a healed self-check refusal was replayed forever (23 Dec 2026)

- Symptom: every `repo` command printed "No sealed snapshot exists yet … repo leases status ended with status 1: the candidate did not load" and tried to publish the tool again, which asks for 2,048 MB. Fleet dispatch and `@semio-tech/assets:build` waited behind it.
- Evidence: `.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/blocked.json` was written on 22 Dec at 19:35. The self-check of the door starts the kernel the store holds (`checkDoorKernelV1`), and all nine kernels were promoted between 19:47 and 19:51. That kernel now starts with exit 0 (`sealed-kernel-check.ts`).
- Cause: the refusal was held for as long as the files of the door did not change, although its verdict depended on the stored kernel. That the kernel of 19:35 was broken is inferred, it is gone.
- Fix: `sealed/📤️promotion/🟦️.ts` `storeRenewedSinceV1`: a `(load)` or `(self-check)` refusal is dropped once another entry of the store was promoted after it; the candidate is then tried once more. Test in `sealed/🧪️tests/🛑️blocked-reason/🟦️.ts` (4 pass), promotion test 1 pass.
- Proven on this Mac: the door was promoted on 23 Dec at 01:41 and `blocked.json` is gone.
- Fleet cargo checks still fail, for another reason: they need 6,144 MB on one worker, and the only ready one (g1-m11) had 2,717 to 3,120 MB.
