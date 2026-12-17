# Disk arbiter (HER draft, TRIAGE #8 item 2)

Not implemented. Design only, until FLIGHT 88 VIEW READY and the answers of RCU and CLN on the floors.

## Problem

Four independent floors decide when disk work starts: mesh 28 GiB, host 22.8 GiB, CAS 27.4 GiB and lane birth. Each collector reacts to its own floor with its own order, so two collectors fight over the same bytes and none knows what the others hold or plan to free.

## One arbiter

One pure planner, one declared policy (schema first), one owner of the free-byte target:

- Inputs, as plain facts: host free bytes, one row per candidate (collector, path, bytes, rebuildCostMs, class, claims from the in-use registry).
- Policy: one `floorBytes` for the host plus per-collector `reserveBytes` (what that collector needs to keep working), all in one schema document replacing the four numbers; the effective floor is the host floor plus the reserves of the collectors that are running now.
- Output: an eviction plan (ordered list of candidates, each with bytes and reason), or `ok`, or `blocked` with the exact bytes missing.

## Value order

value = rebuildCostMs / bytes, lowest value goes first (cheap to rebuild per byte freed). Classes override the order:

1. never: any candidate with a claim in the in-use registry (live pin, lease, symlink consumer).
2. first: temporaries (orphan `rcgu.o`, trash directories, superseded lane units already sealed in the shared cache).
3. by value: sealed units, CAS entries, lane units; an unsealed finished unit is sealed first (item 5) and then ranks like a sealed one.
4. last: deps images and build copies are only evicted when their consumers are gone (registry decides, never the arbiter).

Ties break by older last use, then by path, so the plan is deterministic.

## Execution

The arbiter plans; the collectors execute their own rows through the same ports they have today, each calling the in-use registry right before deleting (item 1). The arbiter re-plans after each batch from fresh facts (bounded batches, progress and cancellation) and stops as soon as the host is above the effective floor. It admits no new lane birth while the plan is `blocked`, and names the missing bytes in the doctor finding (item 3).

## Tests (test-first, twins)

- Vectors in the schema: facts and expected plan for (a) plenty of space, (b) one collector short, (c) two collectors short with a shared candidate, (d) everything claimed (blocked with exact bytes), (e) equal value ties.
- Python model of the order; Rust twin of the planner; a law test that no collector reads a floor of its own any more (the four constants are gone from their modules).

## The floors, found (HER, read-only, JSON policies and schemas under 🛍️products/🦑️repo and 🔨️modules/🏃️process)

None of 28 GiB (30064771072), 22.8 GiB or 27.4 GiB exists as a literal byte value in any policy or schema JSON there. They are derived values (percent of the volume, bounded by declared bytes); the declared inputs are:

| Floor | File (under 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library) | Field | Declared value |
|---|---|---|---|
| Host hard floor (gc, lane birth) | ⚡️caching/💾️storage/🧾️ledger/🎚️machine/🔣️policy.json, derived by machineHostFloorV1 in 🟦️.ts line 105 | hostFreeFloorBytes, hostFreeFloorPercent | 15 GiB, 6 % |
| Host gc start (reserve above the floor) | same file | hostReserveBytes (+ hostReservePercent) | 25 GiB |
| Host watermark soft / hard / hysteresis | 🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json | platforms.darwin.soft/hard/hysteresis (bytes, percent); levels.*.minimumReclaimBytes | darwin 25 GiB 12 %, 15 GiB 6 %, 5 GiB 2 %; linux 20 / 10 / 5 GiB |
| CAS hard reserve (the 27.4 style value) | 🏗️build/🗄️cas/🧬️schema/🔣️.json lines 33-38, computed by casReserveStateV1 in 🏗️build/🗄️cas/🌡️partition/🟦️.ts | sizing.reserveFloorMaxPercent 12; per role reservePercent and reserveFloorBytes (worker 4 % 8 GiB, builder 6 % 16 GiB, cache-host 8 % 72 GiB); admission.hardFloorShare 0.5 | role dependent, bounded by 12 % of the volume |
| CAS low margin (volume compaction) | 🏗️build/🗄️cas/🧊️volume/🗜️compact/🧬️schema/🔣️.json | lowMarginBytes | 20 GiB |
| Lane birth | ⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts line 73 | hostKeepBytes = max(ports.hostFreeFloorBytes(), nativeImageHostFloorBytesV1(volumeBytes)); refuses with detail host-free | the machine host floor above, or the image-volume floor, whichever is larger |
| Mesh / fleet disk collect (the 28 GiB one) | 🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json line 263; 🚑️healer/🧬️schema/🔣️.json line 25 (collect-disk); 🏗️build/🧺️fleet-collect/🧬️schema/🔣️.json line 168; 🏗️build/🚢️fleet-status/🧬️schema/🔣️.json line 54 | disk.floorBytes, collect-disk.floorBytes, floorBytes, workerDiskLowBytes | 24 GiB each (four copies of one number) |
| Doctor warning | 🏗️build/🩺️doctor/🔣️policy.json line 79; 🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json line 214 | hostFreeWarnBytes; minimumFreeBytes | 20 GiB each |

So the real count is more than four: three derivations (machine host floor/reserve, disk-watermark percent bands, CAS role reserve) plus lane birth, which already reuses the machine floor, plus four copies of the 24 GiB fleet number and two 20 GiB warnings. The arbiter schema should own exactly: floorBytes and floorPercent (replacing machine hostFreeFloor*), reserveBytes per collector (CAS role reserves, watermark soft band, fleet disk collect) and one warn margin; the 24 GiB copies and 20 GiB warnings become references to it. The 28 GiB value is most likely the 24 GiB fleet floor plus 4 GiB image growth or a percent band on a given disk; the exact derivation can only be shown at runtime (doctor facts), not from the JSON.

## Exemptions checked

- Mesh sidecar (🕸️mesh): no source file in the directory deletes (no rm/unlink/remove_file found outside tests), so no exemption entry is needed there; its disk.floorBytes is only a trigger that the healer collect-disk action consumes, and the healer's executor must carry the guard.
- "Products" collector: no module of that name. The only hits are cache-gc 🚀️launch, ⌨️command and 🛡️charge-preview, which treat products as a partition name of the cache gc; they are covered by the cache-gc scan root, so no separate root or exemption.

## Open questions (to RCU and CLN)

- Resolved above (floors table). Remaining: confirm the healer collect-disk executor path and its deleters.
- Which of them is a hard stop for the work of others (host) and which only a trigger for the collector itself?
