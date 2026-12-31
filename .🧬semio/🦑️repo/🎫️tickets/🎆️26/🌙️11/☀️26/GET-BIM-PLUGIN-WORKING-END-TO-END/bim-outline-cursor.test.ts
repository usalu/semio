import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
const file = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🧪️tests/🔬️unit/outline-cursor.json";
test("independent Python cursor oracle matches neutral vectors", async () => {
 const vectors = JSON.parse(await readFile(file, "utf8"));
 const python = spawnSync("python3", ["-c", "import json,sys; v=json.load(sys.stdin); print(json.dumps([c[\"offset\"] if c[\"anchor\"]==c[\"query\"] else 0 for c in v[\"cases\"]]))"], { input: JSON.stringify(vectors), encoding: "utf8" });
 expect(python.status).toBe(0); expect(JSON.parse(python.stdout)).toEqual(vectors.cases.map((c: {expected:number})=>c.expected));
});
