import { test } from "bun:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { sourceClosureDigestV1 } from "../🟦️.ts";

export async function createSourceClosureTests() {
  const rows = JSON.parse(readFileSync(join(import.meta.dirname, "🧫️fixtures", "🔣️.json"), "utf8"));
  for (const row of rows) {
    const root = mkdtempSync(join(tmpdir(), "semio-closure-"));
    try {
      for (const [path, text] of Object.entries(row.tree as Record<string, string>)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
      assert.equal(sourceClosureDigestV1(root, row.manifest, row.lockfile).digest, row.digest, row.name);
    } finally { rmSync(root, { recursive: true, force: true }); }
  }
  const root = mkdtempSync(join(tmpdir(), "semio-closure-"));
  try {
    const files: Record<string, string> = { "mod/pkg/Cargo.toml": "[package]\nname = \"a\"\n[lib]\npath = \"../lib.rs\"\n", "mod/lib.rs": "one", "mod/sub/x.rs": "x", "other/y.rs": "y" };
    for (const [path, text] of Object.entries(files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
    const digest = () => sourceClosureDigestV1(root, "mod/pkg/Cargo.toml", "Cargo.lock").digest, before = digest();
    writeFileSync(join(root, "other/y.rs"), "changed");
    assert.equal(digest(), before, "a file outside every source directory");
    for (const path of ["mod/lib.rs", "mod/sub/x.rs"]) { writeFileSync(join(root, path), "changed"); assert.notEqual(digest(), before, path); writeFileSync(join(root, path), path === "mod/lib.rs" ? "one" : "x"); assert.equal(digest(), before, path); }
  } finally { rmSync(root, { recursive: true, force: true }); }
  console.log("source-closure-tests: ok");
}

if (import.meta.main) await createSourceClosureTests();

test("source closure digest ignores dangling links, node_modules included", () => {
  const row = JSON.parse(readFileSync(join(import.meta.dirname, "🧫️fixtures", "🔣️.json"), "utf8"))[0];
  const root = mkdtempSync(join(tmpdir(), "semio-closure-"));
  try {
    for (const [path, text] of Object.entries(row.tree as Record<string, string>)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
    const gone = join(root, "gone");
    symlinkSync(gone, join(root, "plugins/gis/node_modules"));
    symlinkSync(gone, join(root, "plugins/gis/src/dangling.rs"));
    symlinkSync(gone, join(root, "plugins/gis/.66bae2bd1d8"));
    assert.equal(sourceClosureDigestV1(root, row.manifest, row.lockfile).digest, row.digest);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("source closure digest equals the independent oracle", async () => { await createSourceClosureTests(); });
