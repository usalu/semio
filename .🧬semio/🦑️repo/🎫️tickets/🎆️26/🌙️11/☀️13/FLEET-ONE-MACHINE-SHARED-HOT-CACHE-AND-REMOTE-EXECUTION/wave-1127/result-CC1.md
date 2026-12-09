ready to land: CC1a (7 files, queue line 9 right after FX2c, no `after`); stage test 6 new + 39 existing pass, stage typecheck passed, precheck OK. Rebase needed by later stages DG2b (fixtures) and H445A0q (disk-watermark schema/policy), see Follow-ups.

# CC1: worker disk floor (m01 23 GiB, m08 10.6 GiB, m10 16 GiB free with 95-171 GB of cache images)

## Dedupe (first section)
Read `result-H238.md` (worker disk audit, `worker-disk-low` finding), `result-DG1.md` (integrity guard only), `result-DG2.md` (soft watermark, yield), `result-DG4.md`, `result-OPS1.md`, `worker-feedback-2150.md` blocker 11. The capacity machinery already exists and is NOT duplicated: `🌡️host-capacity/🧹️disk-watermark` (policy, schema, pure decisions, controller ticked by the resident warden, real ports), `🧹️gc` (lane planning is lease-aware: `live`/`held` lanes are never removed, idle lanes go oldest-first, retained lanes last), `👟️kick` (in-place hole punching), `♻️reclaim` (due rule). CC1 extends the disk-watermark module in place.

## Why it did not keep worker disks above the floor (found in live code, measured on this host)
1. The floor judged only the free bytes of the moment. Images are sparse and declared large (rust 96 GiB, dependencies 32, products 24, tools 8, graph 6, together ~168 GiB of a 228 GiB worker). Every block an image may still claim is a block the host can lose without any other tenant, so a worker at 23 GiB free with 100+ GiB of outstanding image capacity is one build away from the hard mark; the watermark only fired after the loss.
2. Compaction (the only way to return blocks of an image to the host; freeing files inside an image frees none) required `compactMinimumBytes` 8 GiB AND 20 % of the allocation per image. The kick's own rule (`nativeImageReclaimDueV1`) says that at a tight host (< 48 GiB free) every returned block counts (floor / 8 = 1 GiB, no ratio). On this host the five images each hold 0.05 to 0.9 GiB reclaimable; on a worker typically 1-6 GiB each, never 8: the controller never asked for a compaction while the host sank.
3. Order: at a hard or soft host level the controller started the evicting host reclaim (`repo cache gc --reclaim`) first. When the data lives in images that reclaim is futile for the host (measured in `disk-watermark.reclaim.log` here: "Reclaimed image graph: 2.99 GiB -> 2.99 GiB on the host"), costs hot cache entries, and only after its cooldown could a compaction be considered. Eviction destroyed hot entries for blocks that a compaction returns for free.
4. Not a defect of this lane but listed: images above 32 GiB cannot give blocks back (kick schema `maximumEffectiveContainerBytes`, shards cap at 32 GiB); DG1c (CAS volume <= 32 GiB, queued line ~61) owns the cache server side.

## What CC1a does (schema first: `floor` in `🧹️disk-watermark/🧬️schema/🔣️.json`, authored in `🔣️.json`)
- `floor.engageBelowBytes` 50 GiB, `lookaheadSharePercent` 10, `lookaheadMaximumBytes` 8 GiB, `compactBeforeEvict` true. Below the engage mark the watermark judges `free - lookahead`, lookahead = min(8 GiB, 10 % of the host blocks the images may still claim). The reclaim therefore starts before the volume is full and asks for the target counted from the judged free. State publishes `floor.lookaheadBytes` (the real `volume.freeBytes` stays real).
- `images.compactMinimumBytes` 8 GiB -> 1 GiB and `compactMinimumPercent` 20 -> 5: a compaction is asked whenever an image holds 1 GiB it does not use while the host is below a watermark (the kick's tight-host rule).
- Compaction before eviction: a bytes-driven host start that has a compaction due runs the compaction first; the evicting `repo cache gc --reclaim` follows on the next tick only when the compaction did not help (its own cooldown then lets the host reclaim through). Eviction itself stays `repo cache gc`, which is LRU and lease-aware (lanes `live`/`held` are skipped, retained lanes last), so no entry held by a running lease is evicted; a floor test asserts every reclaim of the controller is that command line.
- Never fill the host: the existing heavy admission (`hostEmergencyBytes`, `diskHostRequiredBytesV1`, growth of a sparse image priced as host growth) is unchanged and now sees the controller react earlier.
- Worker and server: the controller runs in the warden on every machine that runs one (same code path, `createRealDiskWatermarkV1` from the warden main); no worker-only branch.

## Files (stage /Users/ueli/semio-wave-sp/1207/CC1/a)
`🧹️disk-watermark/` `🔣️.json`, `🧬️schema/🔣️.json`, `🟦️.ts` (type `DiskFloorPolicyV1`, `diskFloorLookaheadBytesV1`), `🎛️controller/🟦️.ts`, `🧪️tests/🐍️oracle/🐍️.py` (independent oracle taught lookahead and compaction-first), `🧪️tests/🧫️fixtures/🔣️.json` (two authored traces changed: the compact scenario now compacts at t=0; the hard-replaces-image scenario reclaims 25340307046 instead of 23622320128 = + the 10 % lookahead), new `🧪️tests/🛟️floor/{🟦️.ts,🧫️fixtures/🔣️.json,🐍️oracle/🐍️.py}`.

## Proof
- Red: stage a0 (only the new tests) on live: `SyntaxError: Export named 'diskFloorLookaheadBytesV1' not found` (0 pass, 1 fail).
- Green: `repo stage test CC1/a`: floor tests 6 pass (lookahead equals an independent Python implementation on 6 cases, schema refusals, 1 GiB compaction vs 512 MiB left alone, early reclaim vs calm host, compaction-before-eviction on and off, reclaim command lines), existing watermark suite 39 pass (incl. the Python-replayed full controller trace law).
- `repo stage typecheck CC1/a`: passed (9 files, 6 importers; 25 errors elsewhere not counted, not in stage files).
- Precheck `python3 T/🧰️scripts/precheck/conflicts.py queue.txt 300 ...`: `CC1a OK`, `FX2c OK`.
- Queue: `CC1a` at line 9 directly after FX2c (written atomically).

## Follow-ups
1. DG2b (`chain-conflict:🧫️fixtures@CC1a`) and H445A0q (`chain-no-base/conflict` on disk-watermark schema/policy at CC1a) edit the same files and sit far down the queue; they must rebase on CC1a when it lands (their owners; I did not touch them).
2. Not proven on a worker: m01/m08/m10 are remote and no verb reaches them; the proof is the pure law, the Python oracle and the controller replay. After landing, `repo fleet status` should show `floor.lookaheadBytes` and fewer `worker-disk-low` rows (H238 stage) on those three.
3. Images above 32 GiB (rust 96 GiB on old workers) still cannot return blocks; shards (<= 32 GiB) and DG1c are the structural fix, not repeated here.
