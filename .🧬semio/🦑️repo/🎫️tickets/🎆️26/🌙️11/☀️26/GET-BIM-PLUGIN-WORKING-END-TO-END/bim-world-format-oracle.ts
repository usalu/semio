import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.env.BIM_SOURCE_ROOT ?? process.cwd();
assert.ok(isAbsolute(root), "BIM_SOURCE_ROOT must identify an absolute checkout");
const checker = join(root, "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧊️export-bim-1-gltf/🟦️.ts");
const { measure } = await import(pathToFileURL(checker).href);

const table = await measure(new Uint8Array(await readFile(process.argv[2])));
assert.ok(table.nodes > 0 && table.meshes > 0 && table.triangles > 0, "House GLB must contain geometry");
console.log(JSON.stringify({ nodes: table.nodes, meshes: table.meshes, triangles: table.triangles }));
