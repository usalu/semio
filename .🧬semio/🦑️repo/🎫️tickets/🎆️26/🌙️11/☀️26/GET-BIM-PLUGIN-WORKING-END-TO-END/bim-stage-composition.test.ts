import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { strict as assert } from "node:assert";

const root = mkdtempSync(join(import.meta.dir, "🗑️generated", "compose-test-"));
const generated = join(root, "🗑️generated");
const source = join(generated, "source");
const patch = join(generated, "patch");
const composer = join(root, "compose-bim-stage.ts");
const sha = (data: string) => createHash("sha256").update(data).digest("hex");
function put(path: string, value: string) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, value);
}
function run(inventory: string, successor: string) {
  return Bun.spawnSync([process.execPath, composer, "source", successor, sha(inventory), "patch"], { cwd: root });
}
try {
  copyFileSync(join(import.meta.dir, "compose-bim-stage.ts"), composer);
  put(join(root, "existing.txt"), "live");
  put(join(source, "tree", "existing.txt"), "parent");
  put(join(source, "tree", "reserved"), "new owned file");
  const inventory = JSON.stringify([
    ["existing.txt", sha("live"), sha("parent"), "source"],
    ["reserved", null, sha("new owned file"), "source"],
  ]) + "\n";
  put(join(source, "inventory.json"), inventory);
  put(join(source, "stage.json"), JSON.stringify({ id: "source", bases: { "existing.txt": sha("live"), reserved: null }, deletes: [] }));

  put(join(patch, "tree", "reserved", "child"), "collides with a destination file");
  put(join(patch, "updates.json"), JSON.stringify([
    ["reserved/child", null, null, sha("collides with a destination file")],
  ]));
  assert.notEqual(run(inventory, "collision").exitCode, 0);
  assert.equal(existsSync(join(generated, "collision")), false);
  assert.equal(existsSync(join(generated, "collision.pending")), false, "refused composition must clean its private pending tree");

  put(join(patch, "tree", "existing.txt"), "updated");
  put(join(patch, "updates.json"), JSON.stringify([
    ["existing.txt", sha("live"), sha("parent"), sha("updated")],
  ]));
  const result = run(inventory, "passed");
  assert.equal(result.exitCode, 0, result.stderr.toString());
  const output = join(generated, "passed", "tree");
  assert.equal(readFileSync(join(output, "existing.txt"), "utf8"), "updated");
  assert.equal(readFileSync(join(output, "reserved"), "utf8"), "new owned file");
  writeFileSync(join(output, "existing.txt"), "local successor change");
  assert.equal(readFileSync(join(patch, "tree", "existing.txt"), "utf8"), "updated");
  assert.equal(readFileSync(join(source, "tree", "existing.txt"), "utf8"), "parent");
  assert.equal(readFileSync(join(root, "existing.txt"), "utf8"), "live");

  put(join(patch, "tree", "existing.txt"), "replaced during handoff");
  assert.notEqual(run(inventory, "bad-hash").exitCode, 0);
  assert.equal(existsSync(join(generated, "bad-hash")), false);
  assert.equal(existsSync(join(generated, "bad-hash.pending")), false);
  console.log("Composition preserves exact source, rejects a bad hash and removes refused staging");
} finally {
  rmSync(root, { recursive: true });
}
