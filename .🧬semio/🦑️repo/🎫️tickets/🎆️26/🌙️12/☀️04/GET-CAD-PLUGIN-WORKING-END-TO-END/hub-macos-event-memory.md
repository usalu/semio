# macOS event memory and Hub admission

The resumed host audit at 18:44 UTC showed 2,790 MB available below the 3,276 MB scheduler floor. The macOS process table in `20261210T184642901Z-26300-z01aii` reported `fseventsd` total footprint 7,730 MiB, of which 7,252 MiB was compressed, against 8,086 MiB in the system compressor. The capacity view reported about 505 MB of resident memory for that process. The service is root-owned, live and launchd managed. PID 103 had been running over four days, with one recorded service start and no exits. The repository doctor independently reported high service CPU and the host floor refusal.

All twelve repository-related user mounts sampled in `20261210T184809709Z-27886-b1jb52` had both event-log and Spotlight suppression markers. The repository's hot-volume owner explains that system-data-volume state requires a dedicated seeded volume and only prints a provisioning plan in that case. No mounted image change was needed for missing markers. The real live system-service recovery described by repository doctor requires root. The read-only noninteractive authorization check in `20261210T184750417Z-27502-eh8z0y` returned a password requirement, and the service was left running.

The resumed actual Hub import initially failed at the reappeared incomplete capacity export. The guarded removal of only that integration restored the actual scenario and retained budget import in `20261210T184614525Z-25797-bah6o7`. Its existing idle ledger regression passed eight tests and 109 assertions in `20261210T184614537Z-25798-bzks4t`. No native or client acceptance is claimed. [Exact fleet contract](cad-authenticated-fleet-offload.md)

## Native sampler and recovery checks

The repository's normal per-PID footprint port returned no sample for the root-owned service but measured the caller in `20261210T184914765Z-29068-rj6b76`. The targeted read-only macOS process-table command separately reported 8,309 MiB footprint and 7,755 MiB compressed for PID 103 in `20261210T184947593Z-29612-3pw3x7`. This was a real limit of the current sensor's access, so its missing footprint is not a low-memory reading. A signed local leaked-process dry run was requested under `9e3166290e6e`; its short observation window expired with request pending and no action was taken.


## Doctor integration boundary

The active doctor is native Rust, not the TypeScript sampler: `🔎️probes/🔔️event-daemons/🦀️.rs` projects RSS and CPU from the shared process table, and `🧮️analysis/🦀️.rs` applies RSS/CPU thresholds. `🔌️ports/🦀️.rs` already has an injectable bounded cancellable `Runner`, so a single fixed `/usr/bin/top` observation can be placed behind that port without affecting capacity admission. A complete change must add optional, separately named footprint and compressed facts to the closed schema and public types, hold exact daemon identity across process listing and probe (PID reuse or exit must become unknown), extend native analysis and bilingual finding data/text, and provide non-Darwin/missing/timeout behavior and native tests. This is cross-owner integration and cannot be compiled under the current host capacity; no production changes were made.

A ticket-local strict parser experiment and language-neutral vectors (`darwin-top-memory.test.ts`, `darwin-top-memory.json`) use the actual observed `PID MEM CMPRS` row, fractional units, wrong or duplicate PID, malformed data and unknown compressed data. Registered light Bun run `20261210T185126248Z-31119-u6mn14` passed 1 test / 7 assertions using AJV and SQLite comparison. This proves only the proposed text parsing against fixture expectations, not native integration, full top variations, a race-free PID binding, or a live doctor result.


## Doctor implementation

The native event-daemon doctor now calls the existing cancellable `Runner` with `/usr/bin/top -l 1 -pid <pid> -stats pid,command,mem,cmprs`, bounded to five seconds per selected daemon. Parsing requires exactly one matching PID and program; footprint and compressed measurements are independent optional facts distinct from RSS. A separate bilingual diagnostic finding compares observed footprint with the existing doctor memory warning/error bounds. No capacity admission, warden, restart, or automatic action changed. PID and command are checked, but a same-name process restarting with the same PID between the two observations is not distinguishable by this sample. Missing, malformed, timed-out or unavailable top output leaves the supplemental fact absent.

The actual read-only command using that exact shape succeeded in `20261210T185434026Z-34309-di11aa`: PID 103 `fseventsd`, 8,891 MiB footprint and 8,364 MiB compressed. Fixture and AJV schema/rule validation, with SQLite expected-value comparison, passed 2 tests / 12 assertions in `20261210T185559444Z-35704-2rt5o2`. Native Rust tests were added for the runner, identity, unknown values and diagnostic but not compiled or run due host pressure; the fixture parser is a separate implementation and is not proof of native correctness.

## Fresh release queued

Managed run `20261210T185440385Z-34406-os5h30` requests one job and 3,072 MB for the exact fresh-cut authenticated release. At 18:57:50 UTC, the native CLI parent and scheduled admission child were alive. Its command output remained at host recovery and had received no admission or scenario marker. This is a verified live wait.

The repository doctor now has an optional macOS event-daemon footprint and compressed-memory probe. The bounded live process read and schema/SQLite fixtures passed. Native compilation and execution of the new Rust tests remain outstanding, and admission policy was untouched.

## Native validation and verified wait

At 18:58 UTC, both the native wrapper and its scheduled admission child were confirmed alive for `20261210T185440385Z-34406-os5h30`. The real ledger identified the 3,072 MB request as waiting, and output showed host recovery with no release or client result. The host still reported warning pressure. A registered read-only Rust toolchain check showed the installed stable label has no manifest, so that toolchain could not supply an independent syntax-only check. No download or unadmitted compiler was started.


## Ingress reclaim edge

The gate again imported and called `reclaimHostGrantV1`, which its decision owner does not export. The schema and existing cross-language fixture describe idle charge and observation clocks; they do not authorize a live holder to remove its Original grant mid-operation. The half-landed autonomous release integration and its exclusive CPU scratch were removed while keeping idle clocks, sidecar statistics and normal cleanup. Existing fixture/independent Python-oracle and live-holder tests passed 8 tests / 109 assertions in registered light run `20261210T195406770Z-90417-a4stah`. A separate Hub ingress smoke is delegated to the root coordinator.
