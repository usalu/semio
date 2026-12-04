# Control plane progress at 13:16 CET on 4 December 2026

## Delivered and measured

The installed macOS release passed 24 release checks. Its median help and version times were 9.1 and 8.7 ms. The current candidate also rejects malformed dependency commands in Rust before starting the installer. It passed 42 English and German rejection cases at a warm median of 7.23 ms and 12 accepted cases preserved their normalized requests. The shared schema and parser passed 158 assertions across six Bun tests and the Rust corpus test. Actual package provisioning is a separate open check.

Agents can see external task receipts in the dashboard after reconnecting. The corrected candidate checks the checkout identity before accepting or displaying a receipt. A native Linux guest ran the public MCP request through the daemon to the visible terminal in 75 ms in English and 83 ms in German. macOS passed all 55 dashboard journeys. Native Windows runtime verification is outstanding.

Other fixes include isolating concurrent command execution, releasing children after cancellation, and bounding an unavailable store read that previously held a command open for up to two minutes.

## Schedule and capacity

At 13:16 CET the current release build had emitted 358 of 399 compiler artifacts in roughly 690 seconds. The release owner estimated 3–4 minutes to finish that build from earlier link times. Activation requires a new sealed source cut containing the dashboard fix, verification of its digest and release gates. The complete Rust migration has outstanding command execution paths. A final date needs a verified inventory and timings for the remaining work.

Four of four agent slots were active. The 10-core Mac with 16 GiB RAM sampled 78% CPU idle, 830 MiB unused physical memory and 16 GiB free disk. The outer build reserved eight CPU slots and 3,587 MiB. Its compiler used one slot, with a sampled process-tree peak of 2,009 MiB. The scheduler budgets global heavy units even when they are absent from this command graph. Native fallback lets local tests proceed alongside fleet development.

## Changes with the largest expected payoff

1. Use the actual Cargo unit graph when estimating concurrent compiler memory. Preserve conservative bounds for unknown units, reserve for expensive final links, and report the graph size, effective job count, limiting resource and sampled peak. Benchmark the same release graph with a comparable cache before claiming an improvement.
2. Keep the public command schema, bilingual examples and portable test vectors together. Run the same accepted and rejected requests through the Rust frontend, independent schema validator and real public command. Distinguish parsing success from successful execution. This caught a real mismatch in dependency selection.
3. Bind each release candidate and its test evidence to immutable source and executable digests. Reuse verified compilation artifacts across successive cuts. This allows dashboard, command and fleet development to continue in a shared checkout during release qualification.
4. Give each command an explicit execution owner and a public test that proves which runtime served it. Track migration by the remaining script-owned execution paths, including successful work, failure and cancellation. Treat frontend-only Rust validation as partial migration.
5. Keep a small end-to-end fixture from the real agent request through the daemon to the dashboard terminal. Run it on each supported OS and add full suites before activation. Record startup, time to visible receipt, disconnect recovery and cancellation latency separately.
