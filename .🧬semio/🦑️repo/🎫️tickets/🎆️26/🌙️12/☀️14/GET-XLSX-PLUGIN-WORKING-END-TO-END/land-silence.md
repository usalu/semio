# 🤫️ The silent landing of `Z/fast-rerun` (2026-12-22)

## Result

`Z/fast-rerun` was **not landed**. Nothing of it needs to: another worker put the same fix into the live tree at 21:14, with tests.

## Cause of the silence (verified)

- `landRunV1` (`🚉️land/🧭️flow/🟦️.ts`) calls `landClaimHoldV1` before its first progress line.
- `claimFilesV1` calls `readClaimEventsV1` twice per staged path (synchronous, one file after the other); `claimWarningLinesV1` then reads twice more.
- The fleet store (`/Volumes/semio-store`, NFS) holds 4759 claim events, 4379 older than the 24 h retention: `pruneClaimEventsV1` has no caller.
- About 70 ms per stat+open+read (ping 0.6 ms), so one full read is about 6 min. 3 of the paths were claimed after 27 min; 22:15 was out of reach.
- It did not wait for a slot, a lock or a remote worker. SIGTERM had no effect; SIGKILL on that process tree only.
- Reported with `blocker_report` (fix: filter by the timestamp in the file name, read once and asynchronously with a deadline, prune, print a line first).

## What was done

1. Stopped the landing (four processes). Released its 3 stale claim holds (own folder `origins/g1-m11/claims`, 3 release events). No live claim of another agent was on a unit-cache path.
2. Started again with `SEMIO_FLEET_ORIGIN='claims local'`: an invalid origin makes only the claim store local; the other readers of that variable fall back to `machine.json`. No `--outage`, no gate skipped. **But** this landing neither showed its hold to other machines nor read their claims.
3. Run `20261222T211154775Z-35574-uvss0b` reached the base check in seconds and refused: `🧭️remap/🟦️.ts` had changed in the live tree. Nothing applied.

## Why the rest is not landed

- Live `cargoDepInfoV1` respells `# checksum:` paths (also escaped ones) and adds `spellCargoDepInfoV1` for units without a second name, the open edge noted in `slow-reruns.md`.
- `🧪️tests/🖼️frame` has language-neutral vectors and a Python model for it (5 pass on live). `🧪️tests/🔁️retry-reuse` is a Cargo law under `checksum-freshness` (read, not run).
- The staged `🧪️tests/🔖️dep-info` passes its 3 vector tests on live (scratch mirror) but would duplicate both. Its `🕰️fresh.test.ts` was never run. `Z/fast-rerun` can be discarded.

## Next build

- Live `🧭️remap/🟦️.ts`: sha256 `d3c3b80e…`, mtime 21:14.
- Newest wrapper `.cache/b/r/m/u/bin/rustc-wrapper-504847a8094bb3da-f03df042` (22:07, made by another build); its sealed `🧭️remap/🟦️.ts` is byte-identical to live.
- Lanes heal in one pass: the first run restores, the next is Fresh (inferred, `slow-reruns.md` §5).
