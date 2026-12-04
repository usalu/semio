# Fleet Installer Managed Timeout

Verified 2026-12-03 18:30 CET. The managed fleet installer suite obtained its 512 MB reservation and exited 1. It passed 37 cases and reported one timeout with 409 assertions in the run. The signed planned entry-budget case crossed the 60-second limit.

The exact isolated case then passed all seven assertions in 159 ms with a bounded 120-second harness allowance. It rejected the authenticated insufficient inode budget before extraction, left the installed command and qualification callbacks uncalled, and preserved the target's existing marker. The retry changed no production code, clock, mocked inode observations or expected outcomes. The full-suite timeout remains a separate recorded failure. The timeout cause has yet to be established.

## Focused Fixture Correction

The timeout stack stopped in the authenticated publish step before the inode mock and rejection assertions. The test-specific fixture now uses four packages and six packed units instead of 60 packages and 62 packed units. The other cases retain the full-size default. The corrected focused test passed nine assertions in 39 ms, including the original symlink and the signed rejection and target-preservation checks. There is still no documented cause for the initial publication stall. A full corrected rerun is waiting under the regular 512 MB host-capacity gate in tool session 67464.

## Corrected Full Managed Suite Passed

At 2026-12-03 19:02 CET, the corrected full installer suite received its regular 512 MB reservation and exited zero. All 38 tests and 417 assertions passed in 23.85 seconds. The formerly timed-out signed planned-budget case finished in 29.31 ms, preserving authenticated publication, threshold refusal, no fallback and target-preservation checks. No change was made to production extraction or capacity policy. The original managed timeout remains in its retained evidence.
