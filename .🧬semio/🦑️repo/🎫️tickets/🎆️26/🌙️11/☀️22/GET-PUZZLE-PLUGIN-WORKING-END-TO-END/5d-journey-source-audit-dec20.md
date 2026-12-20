# 5D journey source audit, 2026-12-20

The current 5D lifecycle reads the actual board and world window kind IDs, uses the declared duplicate shortcut, and projects the board positions with the same camera equation as the existing board test helper. The 5D world emits part IDs and 3D origins consumed by the journey. Its grid-based selection could miss an occluded duplicate, but no current browser observation establishes that failure. No speculative product or journey change was made.

A current-source Bun run of the 5D SQLite projection/reconstruction suite passed 35 tests and 875 assertions, including independent SQLite serialization, authored values, malformed relationships, and cancellation. The 5D scenario registration test passed one test and six assertions; it does not execute browser steps.

The 5D host/retained mutation and close-before-recovery path still lacks a current-source native execution because the locked `pin-project-lite` 0.2.19 source is unavailable. The recovery changes in `native-verification-dec20.md` remain uncompiled and unverified. These results do not prove activation, a published component, or either localized browser journey.
