# Rust control plane progress · 5 December 2026, 13:28 CET

## Delivered and verified

The optimized macOS release built from 643 selected owner inputs passed 11 planner groups, 18 interface groups and 195 snapshot assertions. The public Graph and Project queries passed a further 47 and 46 assertions respectively using only sealed first-party bytes, including cancellation with exit 130. In the English Graph comparison the retained path took about 6.0 s and Rust took 74 ms. Warm APFS cache lookup improved from 130 ms to 11 ms median over seven paired runs. These are command-specific measurements.

In a newer development build, warm workspace verification fell from 16.83 s to 5.50 s median across six paired runs over 184,624 entries, preserving the digest. Stage now detects same-size edits even when timestamps are restored. Eight snapshot workers previously could hang on an open, partial input after interruption. The development actor exited with status 130 and no partial stdout within 33–40 ms for each. The same executable subsequently passed 19 positive protocol tests with 129 assertions. The combined successor release still needs qualification.

The dashboard harness measured first interaction at 48–49 ms. It also cancelled genuinely queued work before execution. Cold preparation is still expensive. One full Go dashboard journey spent 304.53 s capturing and cloning the workspace, then 7.72 s on Go itself.

## Schedule and platform coverage

The prior Linux ARM64 candidate ran on an Ubuntu guest, including an independently verified build-route diagnostic across 34 operations. The 643-input Linux cross-build has passed normal disk admission. The preceding comparable build took 14 min 32 s. Around 13:45 CET is a planning estimate for its next compile result, with fresh guest qualification to follow. Windows AMD64 linking previously succeeded. Matching Windows compilation follows Linux because both compete for disk. Native Windows runtime qualification still requires a functioning Windows execution host. No defensible date yet covers the whole Rust migration and all interactive and platform requirements.

## Capacity and current risks

All four agent slots were assigned. This host reported 10 logical CPUs and load averages of 9.53, 8.12 and 8.73 at 13:27 CET. These figures measure runnable demand, not CPU utilization. The Linux build used one compiler job and a 3,584 MiB reservation. Its admission observed 4.71 GB of free storage against a 4 GiB minimum. Other launches use normal resource reservations. The host has 16 GiB physical RAM. No instantaneous host-wide memory use percentage was measured for this report.

The Windows fleet service repeatedly stopped around its silent workspace-capture stage. The last two completed attempts ran 894 and 848 seconds without recorded productive activity. Current receipts cannot distinguish slow useful work from a blocked operation there. Local verification and cross-compilation continue independently.

## Development speed priorities

1. Publish one immutable source manifest, toolchain identity, executable digest and command for each candidate. Run the same language-neutral contracts locally and on the fleet and attach platform receipts to that identity. The strict Graph and Project checks demonstrate how to prevent accidentally testing changing source.
2. Emit real counts of files inventoried, verified and copied through the existing build event stream. Surface those counts to humans and agents together with queue, capture, clone, compiler and execution times. A stalled I/O operation should remain visible to the watchdog.
3. Declare and test each task’s complete input scope so a small job can reuse a verified snapshot safely. The full Go package can read arbitrary files, so source filtering needs an explicit contract before it can shorten the 305-second path.
4. Share verified dependency artifacts across builds and retain immutable first-party evidence per revision. Schedule compilation by actual free storage and measured peak memory. This Linux run reused a namespace holding 55 registry units.
5. Keep performance budgets and cancellation contracts at public entry points. Measure time to first interaction separately from task completion and test cancellation during queueing, partial input, and active work.

Evidence is under the ticket’s generated routes directory, including the 08036a712e99 macOS qualification and extras, strict sealed query logs, Linux admission receipt and snapshot-all-held-input-green.log. The Windows watchdog investigation and dashboard source-preparation analysis are retained in this ticket.
