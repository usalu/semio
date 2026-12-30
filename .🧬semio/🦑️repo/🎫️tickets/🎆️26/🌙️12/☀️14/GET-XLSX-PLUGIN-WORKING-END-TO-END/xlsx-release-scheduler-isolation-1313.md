# XLSX browser release measurement isolation

The four lifecycle lanes use the same receipt-pinned static server log to compute transferred bytes. Concurrent browser sessions could write to that log during a first-load cache test or its reload, so the old concurrent schedule could attribute another session's traffic to the lane under test. The scheduled performance lane already ran alone.

The readiness scheduler now runs the initial lifecycle lanes individually before starting bounded concurrent functional journeys. Its final performance lane still runs alone. The receipt contract remains at 35 required browser lanes. The coordinator asserts the lifecycle group precedes the concurrent work.

The language-neutral schedule specifies both lifecycle lanes, three independent journeys and performance. A SQLite running-count query verified exclusivity and peak concurrency from the runner's event trace. Before the fix it observed two active sessions during a lifecycle measurement (`20261229T131248967Z-48055-j35dl0`). After the fix all 15 focused gate tests passed (`20261229T131313751Z-50738-pnasvg`). No new candidate browser sessions were involved in this scheduler test.

The subsequent cross-epoch clipboard journey raised the gate to 36 lanes. Its independent workbook tooling checks calendar shifting, unchanged time and plain numeric cells, destination styles and exact undo. Promotion refuses a matrix missing that named verdict. The 16 gate tests passed in `20261229T131924003Z-73301-58e60r`. The new browser journey has not passed against a fresh published receipt.

A recheck of the current Repo disk-admission and XLSX staging suites passed 55 focused tests (`20261229T132210795Z-80707-a4msxt`). Rustfmt parsed the updated worksheet-chart and cross-epoch Rust test sources at the exact recorded digests. This is a syntax check, while native compilation and the receipt-pinned browser checks still require the release build.
