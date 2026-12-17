# Retained Preview2 dependency graph

The actual c121 patch source imports `node:fs`, `node:path` and the retained WASI module. The live guard accepted only a different five-import graph that also contains `node:util` and the retained formats module, so it rejected the authentic c121 cut before native work. Both the c121 WASI and formats sources have no imports.

The closed Preview2 policy now declares exactly those two reviewed ordered graphs. The guard still rejects every other graph and dynamic `import` or `require`; the snapshot-row hashes, source bounds, lock and archive verification are unchanged. The real c121 input reproduced the failure in `20261217T095118510Z-26766-6ror1h`. The held and current graphs, extra/incomplete/dynamic refusal vectors with a TypeScript-parser and SQLite oracle, and the actual c121 snapshot-row-bound preflight under an issued control passed in `20261217T095221450Z-27558-jq7b2i`. The existing live closure test also passed in `20261217T095232247Z-27764-zzi4nk`.

The changed production files are `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/📸️retained-preview2/🟦️.ts` and its `🧬️schema/🔣️.json`. No native build, archive fetch or publication was run.
