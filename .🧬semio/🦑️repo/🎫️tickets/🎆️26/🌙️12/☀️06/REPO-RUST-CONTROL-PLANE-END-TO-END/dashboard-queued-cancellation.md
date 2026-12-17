# Cancelling a queued dashboard start

A queued launch can be withdrawn before its request reaches the daemon. The first Stop or Kill already removed the queued request and gave the retained row exit code 130. The row had no end time, and another Stop or Kill fell through to daemon IPC with the unsubmitted session ID.

The withdrawal now uses the existing local settlement path to record the exit and its time. Repeated Stop and Kill actions on that exited pre-start row leave the settlement alone. The receipt and process-incarnation paths still own cancellation for starts and processes known to the daemon.

The neutral `queued-cancellation.json` covers three local cancellation sequences and two running-process controls. The terminal law starts a task through the launcher in English and German, checks stable settlement, and verifies that restoration sends no cancelled launch. Its running cases check a single incarnation-scoped Stop and subsequent Kill escalation. The independent SQLite oracle reproduced all five expected settlement and wire sequences in run `20261216T062201114Z-6022-nlmxlj`. The scoped whitespace check passed in `20261216T062239802Z-6685-fsz3qx`. Pinned Rustfmt parsed both changed Rust files in `20261216T062614408Z-13257-n5c0pq`.

The exact Rust terminal test is staged in the existing standalone fixture harness. It awaits the paired release public checks because the shared compiler lane has been under memory and disk pressure. No TUI process was launched.

The cancellation source, event law and neutral fixture match the compiler's new held cut `4b5bf3683536b23a578041a1bbb7d6ab26fa58d1515169faf8520b1c21dcd013` in `20261216T063450462Z-20855-9sp2qx`.

The held release stopped at CLI source admission before producing its executable or test dependencies. Run `20261216T063429738Z-20340-wd1vik` measured 18,948 active CLI lines against the 18,500-line limit. The earlier release dependencies had already been retired. The independently checked fixture and the staged Rust event test remain available for the next eligible cut.

The frozen cancellation methods were then compiled directly with the Rust standard library and an in-memory wire transport. Run `20261216T064757129Z-36725-59nafn` passed all five neutral transition cases using the real cancellation, settlement, control and queue-flush methods. The full terminal event handler law still awaits the release dependency archives.

The replacement release passed source admission in lane `q0571dd`. The cancellation implementation and fixture match the replacement frozen cut `3e96b667587b30a658c63f3f394c81a5e002879443fee5a943eb5961d8d8bd45` byte for byte in `20261216T065442060Z-46829-yhq8pv`.

The linked terminal handler suite passed the bilingual queued Start settlement and repeat cancellation case alongside the existing preconnection launch case. All four in-memory task-action tests passed in run `20261216T074504691Z-44508-xrle3c` against q0571dd release dependencies.
