ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H264/stage -- gate check pending (train). READY (typechecked + touched tests run, on the coordinator, see Proof). Land order: independent; bases are live at 16:05 (H243/H238/H240 already landed). Continues H259.

# H264: fleet collect gaps

## Findings (from S/origins/g1-m07/partitions.json, collect-result-*.json)
- The 56 GiB image is `.cache/scratch/61240-process-jHHe2l/h197-udrw-32-krZddG/i.dmg` (census row `cache/scratch`, 60.4 GB). Causes: the scan only walked tickets + the role's `{tmp}` and never entered `.cache`; anything below `.cache` was also "declared". Probably also still attached (H197 run cut mid-test, mount dir `m`): "attached" kept it forever.
- Real `collect --all` (15:05, 17 workers all done): freed 5.17 GiB in total: m07 1.93 (overlays), m11 1.95 (overlays), m02 0.64 (leaked images), m15 0.64 (overlays); every other worker 0. unit-cache and content-store freed 0 everywhere. Dry runs: m07 1.93 overlays, m02 0.64.

## What the stage does (13 files)
1. Leaked images: roots = tickets + `{tmp}` + every folder of `.cache` except the partition store `.cache/b` (the census' `cache/<name>`), each root with its own entry budget; "declared" is now only below `.cache/b`, `fixed.dmg`, or beside `image.json`. An attached image (hdiutil plist / losetup) that nothing else holds (the `diskimages-helper` is not counted), no live creator, past the age limit is reported `attached-foreign-aged`/`attached-creator-gone`, detached (`hdiutil detach` of its first whole disk, `losetup -d`, never forced) and removed; a failed detach is kept as `detach-failed`. The answer names the scanned roots.
2. Ticket output of OPEN tickets on request: `sweepTicketGeneratedV1(..., {requested:true})` applies the short-volume rule (big >= 1 GiB, idle >= 24 h, no holder: `open-pressure`) and measures kept folders; the collector always passes it.
3. Kept items: new optional `keptItems` per class row (path, bytes, reason; at most 200, paths/reasons clamped so the signed record always validates); printed one per line plus "N more not listed"; removed items are printed in full (was 5). Kept reasons for tickets/overlays/images have en/de texts.
4. unit-cache dry run: `estimateUnitStorageV1` (same four stages as the reclaim, as dry runs, nothing claimed or removed) replaces the refusal `dry-run-unmeasurable` (message removed).
Texts en/de (schema Messages, both languages and placeholders checked by existing law). Python oracle (`🐍️.py`): decision table (now 11 reasons, 3000 random facts), plist/losetup/lsof parsers.

## Proof (coordinator, one process at a time, load 35-45, nice 10; no worker/slot was free for 5 min, all four slots taken by H219/H261/H266/H269; overlay of live + stage built by ov4.py, removed)
- fleet-collect tests 17/0 (incl. oracle on 3000 facts, parsers vs plistlib, detach flow with fake ports, kept items bounded/clamped), ticket-generated tests 14/0 (new: requested rule equals the short-volume rule on a calm and an unmeasured volume), unit-cache units test: new estimate test passes; the existing test "the explicit reclaim retires lane units ..." FAILS ON LIVE TOO (host free space moves between two measurements; not touched here).
- strict tsc (library tsconfig) over the 9 staged .ts and their imports: 0 errors.
- Never ran: `repo land check`, the real hdiutil/losetup/lsof output of a worker (the parsers ran on this Mac's real `hdiutil info -plist` sanitized + synthetic), Windows/Linux, a real detach.

## After landing (role restart on workers within ~15 min)
`repo fleet collect g1-m07 --what=leaked-images --dry-run` must list `.cache/scratch/61240-.../i.dmg` as would-remove (reason attached-foreign-aged or foreign-aged); then the same without `--dry-run`. If it is kept, the kept line names the reason (open-handle = another process holds it).
