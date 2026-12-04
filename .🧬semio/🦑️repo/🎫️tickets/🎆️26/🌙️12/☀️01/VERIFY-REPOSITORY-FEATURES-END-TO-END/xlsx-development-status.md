# XLSX Development Status

## Development server

Vite 7.3.7 is running in prototype mode at http://127.0.0.1:6073/. HTTP 200 was verified for the main page, the Vite client, and the XLSX-specific browser entry. This covers startup and routing. The session uses the existing prototype Office WebAssembly bundle, so these checks do not verify a fresh build of the workbook core or an edit-save-reopen cycle.

The first launcher was suspended while still waiting for its reservation. The Warden matched the Vite path embedded in the launcher's arguments. A launcher script now starts the Vite child only after the parent receives its 512 MiB reservation. This run keeps the memory guard active and uses ticket-local data.

## Progress and outstanding verification

The ZIP directory scan now spends a bounded amount of work per turn. The extracted implementation agreed with Python ZIP behavior, including the long-comment case. Earlier focused native child-row and scalar tests passed on their own snapshots.

The current native model and worksheet suite, reactor natural-save suite, and original-decoder close fixture all ended with lost-runner scheduler errors on their respective snapshots. Those runs produced no final test verdict. The Store recovery retry is testing the original retained-field semantic maximum. The native construction and TXT agents are validating the corresponding custody and decoding paths. The current workbook milestone still requires a clean native and browser edit-save-reopen pass. There is no reliable completion time while native runs are losing runners. The dev server is already available.

## Resource use

Three execution agents and the coordinating chat ran in parallel. This 16 GiB host has reported memory warnings and more than 4 GiB of swap in use during concurrent native compilation. Memory and scheduler admission were the immediate limits. The host guard stayed enabled throughout, and the dev launch used a local admission fallback.

## Longer-term development speed

Use a small native and browser replay with the same language-neutral workbook fixture, key shared build outputs to dependency closure and toolchain, and give dev startup an interactive capacity class. Track scheduler, compiler, and test outcomes separately. Retain the identity and pause intervals for each runner so an interrupted build can be diagnosed and retried without losing earlier work. See the scheduler pause report for the changes and test coverage.
