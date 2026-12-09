# 🔎️ Component Model File Budget Refused Every Semio MCP Start (2026-12-08)

## Symptom

`repo dev mcp stdio os …` (the `semio` entry of `.mcp.json`) never served. Both admitting the published native server and rebuilding it failed with:

```text
Artifact manifest disagrees with original owner or file budget
```

## Root cause

- The model publisher `🔌️plugin/📦️model/🟦️.ts` (`publishComponentModelEvidenceV1`) writes `semio-host-guest-contract.json` (`HOST_GUEST_CONTRACT_RECORD_FILE`) into every component model generation. The model reader `📦️model/👓️reading/🟦️.ts` expects it in its roster.
- The request `componentModelRequestV1` in `📦️model/📋️contract/🟦️.ts` sets `maximumFiles` from the model Protocol, actor preparation and emitter binding names only. It does not count the contract record.
- A full prototype generation therefore holds 9 files (`emitter.json`, the contract record, `🌱️actor.json`, `📦️actor.semio`, `📦️component.wasm`, `🔣️.json`, `🛂️.descriptor.semio`, `🧾️receipt.json`, `🧾️sources.json`) against a budget of 8. The note model failed this check first.

## Fix

- `componentModelRequestV1` now counts `HOST_GUEST_CONTRACT_RECORD_FILE` in its file budget.
- `readRepositoryArtifactManifestV1` (`🦑️repo/…/👓️reading/📥️inspection/🟦️.ts`) now names the expected and found owner and file count when it refuses. The refusal used to give no clue which side disagreed.

## Test

`📦️model/📋️contract/🧪️tests/📏️file-budget/` holds three files:

- `🥒️.feature`
- `🔣️.json`: the fixture with both rosters.
- `🟦️.test.ts` with Bun, plus `🐍️oracle.py`: the Python oracle independently derives the roster sizes from the schema documents.

Result: 2 pass (pinned bun 1.4.2).

## Result

After the fix the server comes up and `🧪️flow-smoke.jsonl` passes (`context_resolve` and `capabilities_search`). The gis and stdio models predate the contract record. The launcher reports them as `withheld until republished: Exact complete model roster required` and rebuilds them on demand.
