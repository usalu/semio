# Control plane progress at 00:42 CET on December 6

## Verified and repaired

The macOS Rust tool gate now launches real Cargo through either Cargo or rustup and uses one physical grant for a probe and its payload. On the frozen executable, 16 bilingual public cases matched the retained responses and payloads. Eight further cases exercised probe mismatch and a genuine nested scheduler parent. An integration test found that the observer started too late to learn from captured commands. The repaired executable recorded a 62 MiB sample in all three Cargo history classes on success and preserved the history on failure. [Cargo proof](fresh-cargo-native.md)

An earlier optimized Linux binary passed 16 markers in a Linux VM and the Ubuntu devcontainer. Those receipts cover an earlier source revision. A repeated macOS dashboard keyboard test exposed a failure that the smoke test missed. The German archived-task view stopped at row 47 after End while history was loading. Row 127 was expected. The dashboard agent is investigating the ordering of asynchronous page delivery and keyboard intent.

## Timing and remaining risk

The next checkpoint is the fixed-tool regression results and a dashboard reproduction or repair. Allow roughly 10–30 minutes from this snapshot for a first dashboard diagnosis. That is an estimate. The Windows cross-build is a separate milestone. A real Windows terminal and remote worker, the same-source Linux and macOS binaries, and the remaining host-wide transition to one Rust ledger are still on the release path. There is no defensible completion time for the full migration yet.

## Resource use

All four agent slots have assignments covering coordination and integration, release builds, dashboard repair, and independent regression testing. This host reports ten logical CPUs and 16 GiB of RAM. The one-minute load average was 5.65 and macOS reported 70% available memory. Load average is not a CPU utilization percentage. Disk space was 3.41 GB free during the build, below the 4 GiB admission floor for another platform build. Reusing compiled actors for public comparisons allows useful validation while the release writer is active.

## Development speed

1. Give each immutable source manifest one build owner per target/profile. Reuse the resulting executable for independent public suites and retain its digest in each receipt. This avoids repeated links and distinguishes verification on an older revision.
2. Reproduce paging races with a deterministic event fixture that delivers End before the final archive page. Keep the PTY test for the real keyboard path and repeat it in each language. This shortens the edit cycle and catches behavior hidden by fast smoke runs.
3. Measure queue wait, source preparation, compilation and execution separately. A previous Go job spent over five minutes preparing source and acquiring a lane, then 7.72 seconds executing. Prioritize reusable source snapshots and a warm build lane, and check gains against that breakdown.
4. Share language-neutral command vectors and expected public responses across Rust, retained reference tools and platform runners. Use real child/parent and cancellation checks where a fixture alone cannot prove kernel behavior. Record which exact revision each target actually passed.


## Follow-up verification at 00:43 CET

The dashboard diagnosis is complete. Each daemon page contains 16 sessions. End selected the last of the 48 sessions then loaded, and the later refresh preserved that session ID through page eight. The fix underway retains End intent through the remaining pages of that listing. The preference-startup check passed 12 repetitions per language. The archive repair still needs its deterministic regression and repeated keyboard test.

The same macOS binary also passed the ordinary Go public regression, including real cancellation and parent reuse, and all 15 fixed Go capture cases including the ten-second probe deadline. The four Rust capacity library suites completed successfully.
