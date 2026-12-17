# Capacity memory accounting, 2026-12-14

## Root cause
The gate refuses with `memoryUnreachable` when `hostLeastMegabytesV1 > hostPossibleMegabytesV1`.
`hostPossibleMegabytesV1` (host-capacity/⛓️hold-and-wait) is:

    drained  = min(host.availableMegabytes + ours, total)
    possible = max(0, min(drained - floor, (total - floor) * budgetBasisPoints/10000))
    foreign  = total - drained          // "held by other applications"

"Other applications" is therefore the remainder: everything the sampler does not call available and that is not in our
ledger. `availableMegabytes` comes from the sampler (TS `reduceHostSampleV1`, Rust `reduce`), which on macOS read
`free + max(inactive + speculative, file-backed + purgeable)` pages (vm_statistics64 ordinals 0, 2, 23, 22, 34), plus half
of the compressor pages while the pressure is normal.
That omits what the kernel itself counts as free: anonymous pages it compresses on demand. On an active-heavy Mac
(about 270k active, 270k inactive pages, 5.8k free) the page reading is about 5.2 GB while `memory_pressure` / 
`sysctl kern.memorystatus_level` reports 51 percent (8.3 GB). The 3.1 GB difference was booked as "held by other
applications" (11149 MB), possible = 1959 MB < 4096 MB, so every build was refused after 180 s.
Measured proportions (live, same second): `kern.memorystatus_level` is about `1 - (wired + compressor pages)/total`,
i.e. active anonymous memory counts as reclaimable by the kernel.
RSS sums (about 6 GB) were a red herring: the sampler never reads RSS, it reads page queues.

Linux (`MemAvailable`, cgroup room) and Windows (min of available and commit available) were already the OS's own
availability numbers and are unchanged.

## Formula
Before (darwin): `available = free + max(inactive + speculative, filebacked + purgeable) [+ 50% compressor if normal]`
After (darwin): `available = max(pageReading, kern.memorystatus_level% * physical)`; the compressor credit is dropped when the
kernel level leads (the level already counts compressible memory, no double count). A level outside 0..100, empty or
unreadable changes nothing. The pressure level, swap and compressed checks of the sampler are untouched and still read
the (now corrected) share, so critical pressure still refuses.
Admission arithmetic: floor is 20% of the machine (3276 MB of 16384), so a 4096 MB request needs available >= 7372 MB, i.e.
the kernel at 45% free or more. At 40..44% it still waits (the floor is policy, not changed here); at the incident's 51%
possible = 8355 - 3276 = 5079 MB >= 4096 (before: 1959).

## Warden
The warden does not do its own share accounting: `🛡️warden/🔁️loop` reads `readHostSampleV1`/`readHostCountersV1`, the very
sampler fixed here, and `unadmitted` cancels are gated by `level` (guard/danger) from `host.availableMegabytes`.
So it sees the corrected view; no separate change.

## Tests
- `🧪️tests/🔋️available/🟦️.ts` plus fixture `kernel` (recorded vm_stat with the kernel level, incident counters):
  language-agnostic fixtures compared with an independent python reading, the 4096 MB incident (possible before vs after),
  invalid levels, and a live darwin oracle comparing `hostAvailableBytesV1` with `sysctl kern.memorystatus_level` and
  `memory_pressure` (third party) and checking admission at >= 45%.
- `🧪️tests/📡️sampling/🟦️.ts`: probe set now includes `sysctl -n kern.memorystatus_level`.
- Rust `🧪️tests/📡️sampling/🦀️.rs`: `reduce` table test and live sysctl oracle; passed (3 tests).
- TS: `repo test-file` 24 + 14 pass.

## Changed files (under 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/)
- 📡️sampling/🟦️.ts, 📡️sampling/🦀️.rs, 📡️sampling/🍎️darwin/🦀️.rs
- 🧪️tests/🔋️available/🟦️.ts and 🔣️.json, 🧪️tests/📡️sampling/🟦️.ts and 🦀️.rs
- 🎟️capacity/🧮️units/🟦️.ts (darwin probe passes the kernel level)

## Measurements (live, after the fix, generation 4360a388 installed by `repo run repo-mcp:install`)
- `sample.json`: `availableMegabytes` 10977 of 16384 = 67.0 percent; `memory_pressure` 67 percent, `sysctl kern.memorystatus_level` 67.
  The old formula gave 8230 MB for the same host an hour earlier at 76 percent and 5235 MB at the incident.
- Gate lines of the new generation, while waiting for the capacity of others: "need 4096 MB; 2481 MB spare = 10321 MB
  available - 3276 MB floor - 1800 MB reserved" (the 4096 MB request is reachable; waits only behind running builds).
- Incident replay (test `the incident of 2026-12-14`): possible 1959 MB before, 5079 MB after at 51 percent.
- Not changed: the 20 percent floor, so 4096 MB needs the kernel at 45 percent free or more, not just above 40.
