# Inventory and dashboard interaction

## Live coverage on December 20

The loopback dashboard reported 23 machines, 23 outlet channels and eight Shelly devices. The live force view displayed 54 vertices and 61 edges. A browser check measured the bounding boxes after layout and found no intersecting node rectangles. The figures describe one observation and vary with the fleet.

Nine machines exposed AI observations or tool status. Eight remote origins supplied partial application inventory through their worker status records. Only g1-m03 published the new full inventory in the mounted store during verification. Its sidecar reported 349 applications and tools, OS details, one OS account, and a Codex quota window. The dashboard host also probes its own applications directly. Its OS inventory and the worker's combined application and CLI inventory have different coverage.

Older workers need their supervised fleet-host sampler to pick up the new code. The current mesh gate has no targeted sampler refresh. I left healthy replicas and their other jobs running. The locally updated sampler successfully reloaded a later source change. See [worker verification](worker-inventory.md).

The dashboard separates OS users from AI clients. Pseudonymous account fingerprints are shown where provided. Several clients can use one subscription. Quota observations are kept separate from identities where attribution is uncertain. Only Codex was verified with live usage and reset credits. Antigravity was verified with response fixtures. Missing usage, sign-in state or reset eligibility stays unknown. No subscription reset or billable prompt was submitted. See [provider observations](ai-account-observations.md) and [worker quota tests](worker-quota.md).

## Interaction

Search covers machine IDs, hardware, software versions, users, providers and bound outlets. Combine it with status, OS, provider, usage, reset availability, load or event type. Filtered charts, lists and topology share a machine selection. A machine detail always shows its full context. Click a series label to toggle it. Hover a trace or use the arrow keys to inspect readings. The graph inspector follows focus and pointer movement. The force view supports drag, pan, zoom and reset. The browser uses adjoining toolbars and table cells with shared rules. See [chart checks](metric-charts.md) and [graph checks](force-topology.md).

The iOS machine list supports multi-term search, provider and usage filters and resource thresholds. History can focus on one machine. Both wiring and mesh have interactive graphs. The terminal accepts filter followed by search terms, or filter alone to clear them. The aiAccounts panel displays per-client quota and reset information.

## Verification

The native Rust build passed. Fourteen console tests, Ajv wire validation with fresh and stale inventory, enhanced and plain PTY workflows, and Chrome desktop and mobile interaction fixtures passed. Live Chrome checks covered the graph, charts, AI readings, combined filters and the narrow layout. The iPhone 18 Pro simulator completed the expanded XCUITest workflow with no failures. The unsigned generic iOS release build passed, including iPad orientation metadata. Physical-device testing remains open. [Android interaction](android-interaction.md) records the current SDK and test limitation.
