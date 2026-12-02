# XLSX History Conflict Recovery

The German browser history run on 6073 reproduced the undo/edit conflict. The editor announced the preserved draft; Escape discarded it and retyping succeeded. Checkpoint, history editing, archive import, saved-file oracles and persistence passed. The run recorded 70/71 checks: its only failure was the final fault check treating the deliberately provoked `stdio.xlsx.transitional.cell-conflict` warning as unexpected. No retired document-port warning occurred in this run.

The history harness now uses the documented Escape recovery and permits at most one exact cell-conflict warning observed during that race when the conflict alert is present. Every other fault remains a failure, including `actor-document-port.retired`. The warning matcher was checked against the observed warning and the earlier retired-port warning.

The retired-port warning recurred in `🗑️generated/acceptance/history-de.log`. The command previously captured its port before waiting for actor ingress, then routed effects after the port could be retired. A bounded turn lease now retains the exact admitted port through effect routing; retirement stops new admission and waits for leased turns. A command admitted without a live binding checks again at ingress, and unbound commands remain allowed while their backbone effects still require an owner. A completed binding keeps its exact open entry current while an admitted turn drains. Broad type checking was stopped to preserve host capacity.

A subsequent failure prompted a review that found reserved-job completion inside a command routed through the raw port instead of the command's lease. Reserved completions now receive that lease; independent job completions acquire one in their own actor turn. Refusals report route and exact owner condition while remaining errors. A real spawned-job driver regression retires the port during job execution and verifies the completion reaches its original owner before retirement.

## Verification

- German History against 6073: **71/71**, including `faults: []`, conflict recovery, history editing, archive and persistence (`🗑️generated/acceptance/history-de.log`).
- `repo test-file -- '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📡️actor-backbone/🟦️.ts'`: **11/11**; the neutral retirement fixture is also compared using third-party `fast-deep-equal`.

## Files touched

- `🧰️framework/🔨️modules/🛰️backbone/🔗️binding/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📡️actor-backbone/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📡️backbone/🧪️tests/🧫️fixtures/🔣️.json`
- Ticket `e2e-history.ts` (subsequently also edited by coordinator) and this report.
