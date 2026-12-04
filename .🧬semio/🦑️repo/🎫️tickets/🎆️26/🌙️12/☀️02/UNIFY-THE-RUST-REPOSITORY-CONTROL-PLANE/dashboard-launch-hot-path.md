# Dashboard Launcher Hot Path

## Measurement

A standalone dashboard in the real pseudo-terminal harness discovered 50,000 declared commands and walked 768 nested source directories. The test opened an initial Launcher while discovery progressed, reopened the populated Launcher three times, typed the canonical ID of one tool, launched it, checked its exact echoed input, cancelled discovery, and stopped the child. The daemon reported that the selected task exited. The third-party `portable-pty` and `vt100` libraries drove the keyboard and observed the output. Ajv validated the language-neutral fixture and the test names matched the Gherkin scenario.

On macOS arm64, the original debug binary opened three populated Launcher windows in 171, 130, and 127 ms. A 1 ms host stack sample showed the input thread constructing grouped command nodes and tree search keys during window mount. After moving that work to the inventory worker and sharing the prepared model, the paired run took 46, 41, and 41 ms. The original binary failed the test's host-scaled 70 ms median budget. The new binary passed. Cold initial frame time in the paired run was 49 ms before and 47 ms after, and the first usable Launcher appeared 42 and 45 ms after the opening chord. The inventory reached 50,000 commands at 2.69 and 1.43 seconds in that pair. The timings include PTY rendering and polling, and absolute latency varied with concurrent workload.

## Launcher and monitoring

Each discovery publication builds one command hierarchy and prepares search keys for the declared English and German choices off the input thread. A new Launcher shares those rows and keys and keeps its own filter history, selection and expanded folders. Refresh restores those folders in one view update and reconciles the command form against the accepted registry. The UI applies the newest ready publication from each poll and retains usability while a discovery worker is cancelled.

The 10 MiB monitoring scenario revealed two footer clipping cases. A long focused task title could push the link state out of view during a replay notice, and armed keyboard hints could consume space needed to show the connection. The footer now puts the notice and connection summary first and accounts for that width before selecting hints. Notices still precede routine status. Registry oracle expectations now use the authored fixture's `workspace:verify` target and the playground test catalogue uses canonical example IDs.

## Verification

The macOS terminal laws passed 112 tests with one ignored live-store rendering check. The inventory and launcher suites passed 56 and 11 tests. The standalone TypeScript registry oracle passed exact launch resolution and parameter refusal against the real Rust process. The macOS full PTY sweep passed all 38 main journeys and four load scenarios, with one ignored exploration test. In that sweep, the final binary opened the warm Launcher in 42, 48, and 49 ms and emitted first task output in 99 ms. Individual filter keys took 5.9–45.5 ms.

The disconnected ARM64 Linux guest passed all five focused human journeys and all three selected load journeys. The populated Launcher opened in 40, 40, and 45 ms, the first usable Launcher took 45 ms, and the inventory finished in 1.04 seconds. Filtering the whole command ID took 169 ms, first task output took 90 ms, and stop acknowledgment took 3 ms. Individual search keys took 0.5–46.8 ms. The 10 MiB burst retained its live connection marker and reached its final output. Windows PTY timing remains unverified. [Guest runner](run-linux-guest.py) · [Guest probe](linux-guest-probe.go)
