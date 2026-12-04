# Public startup latency

The public `repo bench latency` command now measures the installed repository executable. It passes each operation as individual arguments and runs in the selected checkout. Its former Bun invocation started the TypeScript build script directly, bypassing native startup, the installed dispatcher and the selected generation.

The authored budgets include separate root help and version workloads. Both have a 25 ms reference wall budget with zero additional tolerance. The existing slow build workloads retain their 250 ms tolerance. The common machine speed factor still applies. Nine Bun tests with 115 assertions passed against Ajv and the independent Python model. The same fixtures cover argument vectors containing spaces and Unicode, and distinguish slow native startup from slow build phases.

Five public measurements on the active macOS installation during concurrent compilation gave a 13.6 ms median for help and 10.7 ms for version. Individual help samples were 49.6, 11.8, 13.6, 13.0 and 13.7 ms. Version samples were 15.1, 9.8, 12.0, 10.3 and 10.7 ms. The outer benchmark entered the existing host-capacity queue before measurement. Sample times cover the measured child from spawn through exit.

## Neutral shell locale

With LC_ALL and LANG set to C.UTF-8 on this Mac, root help fell through to Bun to run the system language query. The candidate resolves the user's OS language via the native version resolver. Twenty-five alternating process launches per release produced 62.84 ms versus 15.34 ms median and 90.37 ms versus 18.99 ms p95. The previous executable's profile entered the script runtime. The candidate's profile reached the native help handler and its output matched an explicitly selected language. [Process comparison](verify-native-root-help.py)

The subsequent candidate also removed construction of the whole executable action tree from root help. The 38 native command synopses and bilingual summaries now come from the same catalogue that defines the executable commands. All five Rust help laws passed. The English/German root help check passed 80 assertions through the installed dispatcher. The final paired comparison gave 37.14 ms versus 8.41 ms median and 57.95 ms versus 11.59 ms p95. The absolute figures depend on host load.

## December 3, 19:26 CET — fresh macOS processes

Ten alternating invocations per artifact and operation used the public installed launcher or the frozen debug binary directly. Excluding the first sample, the warm installed medians for version, English root help and German root help were 9.11, 10.76 and 10.08 ms. The debug binary medians were 7.20, 9.66 and 11.49 ms. All sixty processes exited zero. These timings include process creation, output collection, and exit. Disk-cold startup and other operating systems remain unmeasured by this sample. Raw samples are in the ticket generated folder under native-public-startup-samples.json.

## Direct affected-file planning, 3 December 2026 at 20:45 CET

Seven alternating warm process pairs used the same three changed paths, English diagnostics and JSON output. On this macOS host, frozen candidate 2e5f956b had a 21.08 ms median (19.91–50.63 ms). Installed b39d1add had a 573.44 ms median (399.98–1394.97 ms). Stdout and stderr matched byte for byte in every invocation. Concurrent build activity contributed to the spread. The candidate passed the six bilingual affected comparisons and 62 previous public planner pairs. Its graph worker predates the new presentation protocol and failed that contract, so the installed release remains b39d1add. The next integrated build also adds directory-member planning.

## Integrated affected and cache paths, 3 December 2026 at 21:01 CET

Immutable 1c738a96 passed 20 additional bilingual process comparisons for changed directory members, empty selections, a Python oracle, a declared script suite and a changed process test. Its CLI help, graph channel, route catalogue and MCP SDK checks all passed. Independent checks of full public cache status covered eight mounted partitions, 61 areas and 28 bilingual text rows. Across five alternating observations, median cache status was 9.97 ms for fleet-state (previously 3306.75 ms), 94.61 ms for Rust (previously 2183.04 ms) and 338.39 ms for the full ledger (previously 2274.90 ms).

A POSIX test filename containing a literal backslash exposed a routing defect in the previous direct planner: the reported file and Go package acquired an extra directory. The cross-platform vector uses Python POSIX and Windows path models and checks the public Go arguments. The fix converts the host separator only. It awaits verification in the next release.

The old public execution path processed 181,073 checkout entries and spent about 20 seconds constructing a snapshot for a malformed switch. The corrected parser recognizes that refusal before snapshot admission. Valid executions still reach their snapshot owner. Three successful runs of an empty affected directory, including JSON with bail, produced zero tests and a root-snapshot receipt. The native argument cross-check uses the retained parser with snapshot mode off for its diagnostic oracle.
