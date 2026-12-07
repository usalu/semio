import fs from "graceful-fs";
import {join, dirname, basename, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import assert from "node:assert/strict";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../..");
const fixture = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/🧫️fixtures/drifted.json");
const cases = JSON.parse(fs.readFileSync(fixture, "utf8"));
const scratch = fs.mkdtempSync(join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "ns-"));
const results = [];
try {
  for (const row of cases) {
    const worktree = join(scratch, row.id);
    const store = join(worktree, "cache");
    const candidate = row.case === "foreign" ? join(scratch, "foreign") : store;
    const generation = row.case === "wrong-generation" ? "z".repeat(20) : "f".repeat(20);
    const endpoint = row.case === "wrong-name" ? "elsewhere" : "node_modules";
    const target = join(candidate, generation, endpoint);
    const entry = join(worktree, "node_modules");
    fs.mkdirSync(store, {recursive:true});
    if (row.case !== "detached") fs.mkdirSync(target, {recursive:true});
    fs.symlinkSync(target, entry, "junction");
    let drifted = false;
    try {
      const observed = fs.realpathSync(entry);
      const image = dirname(observed);
      drifted = fs.statSync(observed).isDirectory()
        && basename(observed) === "node_modules"
        && /^[a-f0-9]{20}$/u.test(basename(image))
        && dirname(image) === fs.realpathSync(store);
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
    }
    assert.equal(drifted, row.drifted, row.id);
    results.push({id:row.id,drifted});
  }
} finally {
  fs.rmSync(scratch,{recursive:true,force:true});
}
console.log(JSON.stringify(results));
