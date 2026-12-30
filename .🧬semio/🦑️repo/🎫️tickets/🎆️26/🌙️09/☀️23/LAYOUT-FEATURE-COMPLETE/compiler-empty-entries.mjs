/** 🧪️ Compares compiler-store empty entry eligibility with SQLite and exercises physical removal. */
import assert from "node:assert/strict";
import {lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {fileURLToPath, pathToFileURL} from "node:url";
import {Database} from "bun:sqlite";

const owner = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth";
const rows = JSON.parse(readFileSync(new URL("./compiler-empty-entries.json", import.meta.url), "utf8"));
const sql = new Database(":memory:");
const eligible = sql.query("SELECT NOT (?1 IN ('empty') AND ?2=0) AS kept");
for (const row of rows) {
  const {kept} = eligible.get(row.state, Number(row.known));
  assert.equal(Boolean(kept), row.kept, row.name);
}
sql.close();
const {removeUnknownEmptyDirectoriesV1} = await import(pathToFileURL(resolve(owner, "🧹️empty.ts")).href);
const generated = fileURLToPath(new URL("./🗑️generated", import.meta.url));
mkdirSync(generated, {recursive:true});
const space = mkdtempSync(join(generated, "compiler-empty-"));
try {
  const root = join(space, "store");
  const outside = join(space, "outside");
  const concurrent = join(space, "concurrent");
  mkdirSync(root);
  mkdirSync(outside);
  mkdirSync(concurrent);
  for (const row of rows) {
    const path = join(row.state === "arrives" ? concurrent : root, row.name);
    if (row.state === "file") writeFileSync(path, "keep");
    else if (row.state === "link") symlinkSync(outside, path, process.platform === "win32" ? "junction" : "dir");
    else {
      mkdirSync(path);
      if (row.state === "nonempty") writeFileSync(join(path, "sample"), "keep");
      if (row.state === "nested") mkdirSync(join(path, "child"));
    }
  }
  const known = new Set(rows.filter(row => row.known).map(row => row.name));
  assert.throws(() => removeUnknownEmptyDirectoriesV1(root, known, () => { throw Error("custody refused"); }), /custody refused/);
  assert.equal(readdirSync(root).length, rows.length - 1);
  let checks = 0;
  removeUnknownEmptyDirectoriesV1(root, known, () => { checks++; });
  assert.equal(checks, 1);
  removeUnknownEmptyDirectoriesV1(concurrent, known, () => {
    checks++;
    writeFileSync(join(concurrent, "file-created-after-check", "sample"), "late");
  });
  assert.equal(checks, 2);
  for (const row of rows) assert.equal(Boolean(lstatSync(join(row.state === "arrives" ? concurrent : root, row.name), {throwIfNoEntry:false})), row.kept, row.name);
  assert.equal(readFileSync(join(root, "owned-data", "sample"), "utf8"), "keep");
  assert.equal(readFileSync(join(concurrent, "file-created-after-check", "sample"), "utf8"), "late");
  assert.ok(lstatSync(outside).isDirectory());
  console.log(JSON.stringify({cases:rows.length,custodyChecks:checks}));
} finally {
  rmSync(space, {recursive:true});
}
