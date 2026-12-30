/** 📦️ Independently checks the native OBJ resize test’s downloaded ZIP. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
const load = createRequire(process.cwd() + "/package.json");
const { unzipSync, strFromU8 } = load("fflate"), sharp = load("sharp");
const path = process.argv[2]; assert(path, "provide the native test output ZIP");
const entries = unzipSync(new Uint8Array(await readFile(path)));
for (const name of ["model.obj", "model.mtl", "texture.png"]) assert(entries[name], `missing ${name}`);
const obj = strFromU8(entries["model.obj"]), mtl = strFromU8(entries["model.mtl"]);
assert.match(obj, /^v /m); assert.match(obj, /^vt /m); assert.match(obj, /^f /m); assert.match(mtl, /^map_Kd texture\.png$/m);
const { width, height } = await sharp(Buffer.from(entries["texture.png"])).metadata();
assert.deepEqual([width, height], [1024, 1024]);
console.log(JSON.stringify({ entries: Object.keys(entries), width, height, vertices: (obj.match(/^v /gm) ?? []).length, faces: (obj.match(/^f /gm) ?? []).length }));
