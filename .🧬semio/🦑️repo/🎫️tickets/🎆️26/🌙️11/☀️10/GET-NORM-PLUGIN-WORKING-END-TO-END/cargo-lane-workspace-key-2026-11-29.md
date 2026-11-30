# Cargo lane affinity includes the workspace (2026-11-29)

Bug: lane affinity was the crate set only; every `cargo ... --workspace` of one agent session had crateKey `*`, so builds of different Cargo workspaces were twins (one waited 2.5 h) and reused each other's incremental state.

Fix: affinity is now workspace + crate focus.
- `🧵️lane/🟦️.ts`: `workspaceKeyV1(path)` (12 hex of the resolved path), `laneAffinityV1(workspace,crateKey)` (peak/size key), lane.json carries `workspace`; `enterLaneV1(..., workspace?)` persists it.
- `🏊️pool/🟦️.ts`: `PoolLaneV1.workspace?`, request `workspace?`; warm, twin, duplicate grouping and admission `requester` compare workspace and crateKey (`sameFocus`); `acquirePooledLaneV1` takes `workspace` (path).
- `🏊️pool/🎯️product`, `🧩️image` (`laneSizesV1`/`laneMeasuredNeedBytesV1`/`laneImagePortsV1` take the affinity), `🚪️launch` (`reportLaneFullV1` peak by affinity), compiler lane (`CompilerLaneRequestV1.workspace` from the store owner) and the cargo launcher (`withAgentLaneV1`) thread the workspace.
- Lanes recorded without a workspace key read as workspace "" and are neither warm nor twin for any request that names a workspace. Headroom classes (`componentHeadroomClassesV1`, `cargoHeadroomClassesV1`) deliberately stay crate-set keyed: they learn byte needs, not lane identity.
- Tests: new cases in `🚦️admission/🔣️.json` (verdicts from `🐍️.py` oracle, now workspace-aware) and a live acquisition test in `🚦️admission/🟦️.ts`.
