# MCP green import

Finding (2026-12-09): `ready/🟦️.ts:67` imports `greenInstalledV1` from `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts`. Neither that directory nor `⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/` (imported at ready lines 68-69: `greenReceiptsV1`, `greenSelectV1`, `greenTripleV1`, `🧬️schema/🔣️.json`) exists. Rechecked after about 4 minutes of waiting; still absent. `git grep` finds `greenInstalledV1` only in `💻️client/🔌️mcp/📜️script.ts` (also needs `publishGreenRepoReleaseV1`) and the ready module. No implementation under another path.

Decision: nothing implemented. The ready module would still fail on the green-generation import, so a lone `greenInstalledV1` would not make `repo run` work. The script.ts caller also requires `publishGreenRepoReleaseV1`, a publication contract that cannot be derived. The existing ticket evidence `GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/GREEN-GENERATION-IMPORT-EVIDENCE.md` reaches the same conclusion.

Needed from the green-generation peer: the green-generation module, its schema, and the `🟢️green` MCP build module (`greenInstalledV1`, `publishGreenRepoReleaseV1`).
