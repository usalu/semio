# Fleet Workpiece current audit

At 2026-12-30 15:53:51 UTC the authored signed fleet reader reported zero queued, five executing, no claimable and no idle workers. g1-m21 had one running operation, worker refusing, nine slots, headroom false, width zero limited by memory, 6,790 MiB available and a ten-second worker draining cooldown. Its refusal history included draining, implementation-behind and memory. This is a point-in-time admission observation, not a test result.

The fleet host view could not validate the scheduler table because the installed reader rejected a refusal enum. Its free classifications therefore did not establish execution eligibility. The cached why-not-ready answer was 96,397 seconds old. Read-only mesh status showed g1-m21 with 91.3 GB free disk and a live replica daemon, but resynced=false; no exact source match was established. g1-m16 had 22.9 GB free, below its 25.77 GB floor; readiness recorded a failed dependency image needing 27,890 MiB.

The existing fleet-workpiece-tool-readiness audit records an accepted g1-m17 test-file request waiting in managed Rust verification without a test outcome. The fleet-native-check-recheck audit says cargo check cannot select the exact native test filter. The fleet-recheck audit records no exposed binding to a specified source snapshot. No dispatch or worker mutation was performed in this audit.
