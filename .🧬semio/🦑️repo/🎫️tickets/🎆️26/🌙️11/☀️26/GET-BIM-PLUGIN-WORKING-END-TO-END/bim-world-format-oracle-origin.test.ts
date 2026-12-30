import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";

const checker = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧊️export-bim-1-gltf/🟦️.ts";

test("the browser glTF oracle uses the checker from the selected source checkout", async () => {
  const temp = await mkdtemp(join(import.meta.dir, "🗑️generated", "gltf-"));
  try {
    const file = join(temp, "house.glb");
    const oracle = join(temp, checker);
    await mkdir(dirname(oracle), { recursive: true });
    await writeFile(file, new Uint8Array([37]));
    await writeFile(oracle, `export async function measure(bytes: Uint8Array) {
      if (bytes.length !== 1 || bytes[0] !== 37) throw Error("wrong download");
      return { nodes: 7, meshes: 11, triangles: 73 };
    }`);
    const run = (root: string) => Bun.spawnSync(["repo", "tools", "exec", "--light", "bun", "--",
      join(import.meta.dir, "bim-world-format-oracle.ts"), file],
      { env: { ...process.env, BIM_SOURCE_ROOT: root, SEMIO_LANGUAGE: "en" } });
    const exact = run(temp);
    assert.equal(exact.exitCode, 0, exact.stderr.toString());
    assert.match(exact.stdout.toString(), /\{"nodes":7,"meshes":11,"triangles":73\}/u);
    const relative = run("relative");
    assert.notEqual(relative.exitCode, 0);
    assert.match(relative.stderr.toString(), /BIM_SOURCE_ROOT must identify an absolute checkout/u);
    await rm(oracle);
    const missing = run(temp);
    assert.notEqual(missing.exitCode, 0);
    assert.match(missing.stderr.toString(), /Cannot find module/u);
  } finally {
    await rm(temp, { recursive: true, force: true });
  }
});
