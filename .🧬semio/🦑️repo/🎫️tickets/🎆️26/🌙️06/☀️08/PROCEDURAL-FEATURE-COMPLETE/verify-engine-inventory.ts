import assert from "node:assert/strict";
import { closeSync, lstatSync, openSync, readFileSync, readdirSync, readSync } from "node:fs";
import { join } from "node:path";

const marker = ".semio-artifact.json";
const wasmHeader = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]);

function regularFiles(root: string, parent = ""): string[] {
  return readdirSync(join(root, parent), { withFileTypes: true }).flatMap(entry => {
    const path = parent ? `${parent}/${entry.name}` : entry.name;
    if (path === marker) {
      assert(entry.isFile(), path);
      return [];
    }
    if (entry.isDirectory()) return regularFiles(root, path);
    assert(entry.isFile(), path);
    return [path];
  });
}

export function readExactEngineInventory(root: string, owner: string, required: readonly string[], allowExtra: (path: string) => boolean) {
  assert(lstatSync(root).isDirectory(), root);
  const markerPath = join(root, marker);
  assert(lstatSync(markerPath).isFile(), markerPath);
  const actual = JSON.parse(readFileSync(markerPath, "utf8")) as { version: number; owner: string; files: string[] };
  assert.equal(actual.version, 1);
  assert.equal(actual.owner, owner);
  assert(Array.isArray(actual.files));
  assert.equal(new Set(actual.files).size, actual.files.length);
  for (const path of required) assert(actual.files.includes(path), path);
  for (const path of actual.files) assert(required.includes(path) || allowExtra(path), path);
  assert.deepEqual(regularFiles(root).sort(), [...actual.files].sort());
  return actual.files.map(path => {
    const fullPath = join(root, path);
    const stat = lstatSync(fullPath);
    assert(stat.isFile() && stat.size > 0, path);
    if (path.endsWith(".wasm")) {
      const header = Buffer.alloc(wasmHeader.length);
      const fd = openSync(fullPath, "r");
      try {
        assert.equal(readSync(fd, header), header.length, path);
        assert.deepEqual(header, wasmHeader, path);
      } finally {
        closeSync(fd);
      }
    }
    return { path, bytes: stat.size };
  });
}
