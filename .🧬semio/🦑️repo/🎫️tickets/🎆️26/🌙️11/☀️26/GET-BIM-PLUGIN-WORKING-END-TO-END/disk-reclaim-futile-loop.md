# Disk reclaim futile loop

## Findings
1. **Message, not comparison.** The level is latched by hysteresis: once `hard`, it is only left above hard mark + hysteresis (13.5 + 4.5 = about 18 GiB). 15.46 GiB free is inside that band, so the controller correctly stays `hard`, but the start line printed only the hard mark. Fix: when free >= the mark, the new catalog line `startedHysteresis` (en/de, schema `Messages`) names the band and the free space that ends it.
2. **The existing futile back-off never held.** `diskHostFutileUntilV1` already doubles the wait after a futile pass (15 s up to 300 s), but its stability test was exact: any fall of free bytes below the previous pass, or any fall of free inodes (APFS reports changing file counts), reset it to the 15 s base. On a host with a drifting disk that is every tick. Fix (controller, `hostBackoff` and the streak record): a fall counts only when it exceeds `usefulBytes` (256 MiB) or `inodes.usefulFiles` (20000), measured against the start of the streak, so slow drift still accumulates to a restart. The pure function and its Python oracle test are unchanged.
3. `failureMaximumMilliseconds` / `backoff` do not exist in the disk-watermark schema or controller (only in the unrelated owner-pool schema). `💽️failure-backoff.test.ts` imports `diskFailureUntilV1` and `state.backoff`, which are not implemented, so it fails at import before and after this change. Failed host runs (exit code non-zero) are not backed off by this fix either; that is the separate feature that test describes, left untouched. No new policy was added, so the policy JSON is unchanged. The Python oracle `🐍️oracle/🐍️.py` has no host-futile logic and needed no change.

## Files
- `🧹️disk-watermark/🎛️controller/🟦️.ts`
- `🧹️disk-watermark/🧬️schema/🔣️.json`
- `🧹️disk-watermark/🧪️tests/💽️host-backoff.test.ts` (3 new tests, one retuned to a meaningful fall)
- `🧹️disk-watermark/🧪️tests/🧊️below-hard-stuck.test.ts` (falling scenario now falls by useful amounts)

## Tests
host-backoff (8), below-hard-stuck (4), tests/🟦️.ts (40), host-bound (2): all pass. failure-backoff: fails before and after (missing export).

## Live check
Before the second fix (inode tolerance) the warden still started about 13 host reclaims in 3 minutes. After the warden restarted on the new source, `warden.log` showed 1 start (150 to 151) in 3 minutes, 21:41 to 21:44, and the start lines now carry the hysteresis wording.
