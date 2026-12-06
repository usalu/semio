# GIS Status at 03:40 Berlin, December 5

## Verified product progress

The production native Map open path passed its focused regression in 149.81 seconds on source cut `87f3720cda2f`. The Terrain suite passed all 21 cases on `bec3bb655c43`. Focused native Array, TryMap and Tagged Pack checks passed on their own cuts. The final normal signed Hub, GIS Editor and Viewer lifecycle, and a real dev map screenshot remain pending.

## Active release and timing

The trusted Hub supervisor PID 28915 owns one 3,072 MB local compiler job and uses fleet execution for eligible final targets. Its latest captured cut `f8430e3da617` planned 2,226 units. At the checkpoint it recorded 228 Cargo artifacts and no compiler error. Two artifacts were Cargo-fresh. The artifact and plan totals use different accounting. The cut is cold enough that it is still many release steps away from publication. A historical full release reached native Map after about 2 hours 22 minutes and Terrain after about 3 hours 31 minutes before a later Warden termination. Current pressure and live-source retries make completion a multi-hour path under similar conditions, with no reliable finish time. A signed map image can be shared as soon as the real Viewer capture passes.

## Problems and completed fixes

Live edits to Store, XML and plugin I/O invalidated earlier captured inputs. The normal launcher detected each mismatch and recaptured. Corrected exact duplicate Cargo entries in the workspace manifest, Pack JSON manifest and Hub lock, and routed a missing EN1991 edge through the owned lock adapter. The current lock accepted the same 783 external blocks. Split Binary Editor from mutation code to reduce the size of the heavy unit. Added an exact process identity check for recoverable Warden cancellations during Cargo planning. Changed the Hub’s owned release policy to eight codegen units for the Map Editor, whose historical one-unit release build exhausted its grant. Policy tests passed and actual Map Editor release compilation still needs verification.

## Resource use

The current capacity report showed 2,851 MB available on a 16 GB machine with about 36 GB of swap in use and two commands queued. The Hub is using one admitted compiler, and an owned dry-run is looking for retired cache storage. There was about 18.6 GiB free against the ordinary workspace floor of 13.5 GiB. Three parallel research agents checked alternate live routes, historical timing and fleet capacity. Earlier broad fleet execution completed hundreds of units, but small jobs often spent longer waiting for dispatch than compiling. The present build keeps ordinary work local and allows final targets to offload.

## Long-term priorities

1. Add a first-class, signed GIS acceptance profile whose native and guest provider closure, source receipts and credential broker all bind to one immutable input set. Keep a separate check for commands that promise current live output.
2. Share unchanged compiler outputs by dependency and input digest across source cuts. Move manifest, lock, graph and path checks ahead of expensive native work and report all known failures together.
3. Route work using recent queue delay, execution time, artifact transfer time and available CAS headroom. Expose which phase is holding the next unit so capacity can be applied where it helps.

Additional detail and evidence are in [the release timeline](hub-december-04-restart.md) and [the development speed recommendations](development-speed-december-03.md).

## Follow-up verification

A direct signed fleet request pinned to `g1-m02` stopped before placement with an unavailable launcher-bound reader. The public `repo test-file --remote-only` path then confirmed the production Cargo test route and attempted eligible placement. It returned `no-idle-machine` without executing locally. The Hub kept compiling, reaching 253 artifacts with no structured Rust errors at this checkpoint. Status showed one local compiler and zero current fleet compiler units. Fleet cache restores were observed, independently of remote compilation. The standalone GIS2D launch remains a genuine playground route, but its staged component lacks a source attestation, so it needs normal component preparation before a browser can render it. The retired cache preview found zero eligible entries. A separate bounded preview for the over-budget source snapshot cache is queued through capacity admission. [Standalone audit](standalone-map-availability.md) · [Fleet capacity audit](hub-fleet-capacity-audit-2026-12-05.md)
