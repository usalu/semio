# Control plane progress · 5 December 2026, 14:53 CET

## Verified progress

The registered release from the 708-input source cut passed on macOS and booted in an Ubuntu ARM64 guest. On Linux the real MCP, graph and fleet checks and two container workloads passed. A standalone macOS dashboard compiled from the same sealed source. All 708 input hashes matched and all 207 first-party compiler artifacts came from that cut. The dashboard executable uses the development profile. Its bilingual keyboard and fleet tests are in progress. [Dashboard provenance](🗑️generated/routes/5aaddb279f60-standalone-dashboard.json)

A concurrent reader could mistake an active event-log write for a crashed writer and roll it back. Rust and Go now coordinate append, replay and recovery using the same OS-backed lock. Real macOS Rust/Rust and mixed Rust/Go process tests passed, including interrupted waits, recovery and refusal of hard-linked locks. Windows and Linux runtime tests for this change are outstanding. [Ownership tests](event-store-ownership.md)

On separate development builds the 10,800-sibling goal and ticket views improved from 460–469 ms to 8.9–9.8 ms. For a public inventory over 10,804 files, five alternating pairs produced identical output and a median of 392 ms after normalization changes, down from 505 ms. Peak memory fell from 63.3 MB to 61.9 MB. A previous optimized negative search on the whole checkout still took 23 seconds. [Filtered views](filtered-tree-source.md) · [Path measurements](borrowed-path-identity.md)

## Timing and outstanding work

At 14:53 the Windows AMD64 cross-build had reached 274 of approximately 381 first-party artifacts. The release worker estimates about seven more minutes to link, verify and reclaim compiler intermediates, subject to I/O and memory pressure. The next integrated release has 737 selected inputs ready. Actual Windows execution depends on a working Windows host. The enrolled worker is running older code and has not advertised a usable peer. There is no verified whole-project completion date. The last route inventory counted 34 declared families with mixed ownership, including task execution, graph, cache and fleet operations. [Route inventory](public-command-migration-denominator.md)

## Resource use and problems

All four agent slots are occupied by coordination, release engineering, dashboard qualification and process ownership/capacity work. The machine has ten logical CPUs and 16 GiB RAM. One host sample reported load 5.89, normal memory pressure and 7,581 MiB available, while the admission decision allowed 420 MiB headroom. Two active grants measured approximately 2,858 MiB each against the same PID and process birth. Investigation is underway to establish how to count shared physical usage while preserving independent reservations. Windows linking and a second macOS source capture compete for the same disk space. The large dashboard task reached a genuine image-space refusal, so smaller real commands and independent scale fixtures are qualifying other paths. [Capacity sample](🗑️generated/routes/capacity-paired-health.json)

## Changes that would speed future development

1. Give each public operation a schema-owned route record covering arguments, native owner, fallback, expected effects, cancellation and acceptance fixture. Derive the migration report and affected checks from those records. This would give each agent a precise completion criterion and make a whole-project ETA estimable.
2. Build each immutable input set once per target and publish a digest, profile, source receipt, debug symbols and fixture results. Give workers a short local command to rerun one failing fixture against that exact artifact. Preserve Windows runtime qualification as a distinct receipt.
3. Separate the smallest real task lifecycle fixture from dependency-image and maximum-scale tests. Record enqueue, admission, first paint, result and cancellation times independently. A failed disk admission should leave the exact command and reason available for diagnosis.
4. Tie physical memory samples to process birth and ownership. Retain the logical CPU/job and memory reservations needed by each operation. Report time spent in the queue, compiler and qualification separately, and compact verified, reproducible intermediates after the final consumer releases them.
5. Keep representative public timing fixtures with correctness digests. Use the existing full-tree phase trace to prioritize inventory work and use small neutral fixtures for fast iteration before exercising the shared checkout.
