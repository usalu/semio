# Disk Reclaim Audit

Read-only, no deletion. Preserve active signed PID 94364 cut 960ae8cd013b and GIS2D PID 28638 cut 9f029d3b2ba8. The parent supplied 21.9 GiB free, 25 GiB soft, 13.5 GiB hard and a prior 85.55 MiB Warden reclaim. No physical headroom candidate was established.

Official `repo cache status --lang=en` completed and reported Rust image 1.17 GiB above its calculated quota; that is a quota target, not proof of reclaimable host blocks. The owner previously reported zero image-level reclaimable, and Cargo/image areas are owner-managed. Do not remove active lanes or image files by hand.

`repo cache gc --dry-run --reclaim=5GiB --lang=en` started a broad scratch scan during startup; I cancelled this audit's own process to honor the no-wide-expensive-scans constraint. It produced no complete candidate plan and deleted nothing. Official collector help says it excludes leased and recently used units, uses nonblocking area leases and leaves owner-managed Cargo/image stores to their owners. A scoped dry run by a known ledger area is the proper candidate-discovery seam, but none was completed or shown to offer material physical blocks here. Dedupe dry runs similarly scan declared areas and estimate a maximum rather than assured physical release; no estimate was gathered.
