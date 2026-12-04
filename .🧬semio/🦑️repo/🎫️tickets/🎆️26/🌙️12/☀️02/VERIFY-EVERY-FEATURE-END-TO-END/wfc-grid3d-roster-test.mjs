import assert from "node:assert/strict";
import { readFile, writeFile, unlink } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const root = new URL("./", import.meta.url);
const oracle = fileURLToPath(new URL("wfc-grid3d-rendered-geometry-oracle.mjs", root));
const input = JSON.parse(await readFile(new URL("🗑️generated/wfc-grid3d-325625c0ad-authored-6255/authored-evidence.json", root), "utf8"));
const output = new URL("🗑️generated/wfc-grid3d-roster-test.json", root);
async function check(evidence, expected) {
  await writeFile(output, JSON.stringify(evidence));
  const child = Bun.spawn([process.execPath, oracle, fileURLToPath(output)], { stdout: "pipe", stderr: "pipe" });
  const [exit, stderr] = await Promise.all([child.exited, new Response(child.stderr).text()]);
  assert.notEqual(exit, 0);
  assert.match(stderr, expected);
  return stderr;
}
try {
  const original = await check(input, /above: 'air'/u);
  assert.equal((original.match(/above: '/gu) ?? []).length, 10);
  const duplicate = structuredClone(input);
  duplicate.instances[1].id = duplicate.instances[0].id;
  await check(duplicate, /Grid 3D cell roster/u);
  const unknown = structuredClone(input);
  unknown.instances[1].id = "99:99:99";
  await check(unknown, /Grid 3D cell roster/u);
  console.log("Original evidence rejects 10 vertical rules; same-count duplicate and unknown substitutions reject the cell roster.");
} finally {
  await unlink(output).catch(() => {});
}
