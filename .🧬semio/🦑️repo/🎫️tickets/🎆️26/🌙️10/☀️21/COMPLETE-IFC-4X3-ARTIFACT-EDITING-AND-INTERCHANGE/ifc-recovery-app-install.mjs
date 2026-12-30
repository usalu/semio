import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstatSync, readFileSync, realpathSync, mkdtempSync, writeFileSync, linkSync, renameSync, unlinkSync, rmSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = realpathSync(process.cwd());
const digest = body => createHash("sha256").update(body).digest("hex");
const currentApp = "7bc2f8c8fbca0dda4457745e9e880f784e9f2e21d1450bd23d1cd4146aa8a8df";
const targetApp = "ba435693fdf82becefa9095ed8afa0703dc070d363b06e64a853820e816fd18a";
const sources = [
  ["recovery-journal.ts", "b0fefb806d09988dfcc0276fac77ee42721d3d903f494a2840ec53942f203d79"],
  ["recovery-recorder.ts", "f90805204edb2f5a165f7c8047fa87f853a63fa1d157648a5aab72a78c485c19"],
  ["recovery-panel.ts", "0772def92fcc048c60f8c9941c00ca720ce39209870bcc391f864aa75258c666"],
];
const patch = JSON.parse(readFileSync(join(ticket, "ifc-recovery-app-edits.json"), "utf8"));
const app = resolve(root, patch.file);
const parent = dirname(app);
assert.ok(app.startsWith(root + sep) && realpathSync(parent) === parent && realpathSync(app) === app);
const appMode = lstatSync(app).mode & 0o777;
assert.equal(patch.from, currentApp);
const original = readFileSync(app, "utf8");
assert.equal(digest(original), currentApp);
let after = original;
for (const [before, replacement] of patch.pairs) {
  assert.equal(after.split(before).length, 2, before);
  after = after.replace(before, () => replacement);
}
assert.equal(digest(after), targetApp);

function absent(path) {
  try { lstatSync(path); }
  catch (error) { if (error.code === "ENOENT") return; throw error; }
  throw Error("Source target already exists: " + path);
}
const pending = sources.map(([name, hash]) => {
  const path = join(parent, name);
  absent(path);
  const original = readFileSync(join(ticket, "ifc-" + name), "utf8");
  const text = original.replace("./ifc-recovery-recorder.ts", "./recovery-recorder.ts");
  assert.equal(digest(text), hash, name);
  return { path, text, hash, mode: 0o644 };
});
pending.push({ path: app, text: after, hash: targetApp, mode: appMode });
assert.ok(pending.every(({ path }) => path.length <= 256));
const mode = process.argv[2] ?? "--check";
assert.ok(mode === "--check" || mode === "--apply");
if (mode === "--apply") {
  const scratch = mkdtempSync(join(ticket, "🗑️generated", "ifc-recovery-install-"));
  const placed = [];
  let appliedApp = false;
  try {
    const staged = pending.map((row, i) => {
      const file = join(scratch, String(i));
      writeFileSync(file, row.text, { mode: row.mode, flag: "wx" });
      return { file, ...row };
    });
    assert.equal(realpathSync(app), app);
    assert.equal(digest(readFileSync(app)), currentApp);
    for (const row of staged.slice(0, -1)) {
      linkSync(row.file, row.path);
      placed.push(row);
    }
    assert.equal(realpathSync(app), app);
    assert.equal(digest(readFileSync(app)), currentApp);
    renameSync(staged.at(-1).file, app);
    appliedApp = true;
    for (const row of staged) assert.equal(digest(readFileSync(row.path)), row.hash, row.path);
  } catch (error) {
    if (!appliedApp) {
      for (const row of placed.reverse()) {
        if (realpathSync(row.path) === row.path && digest(readFileSync(row.path)) === row.hash) unlinkSync(row.path);
      }
    }
    throw error;
  } finally { rmSync(scratch, { recursive: true, force: true }); }
}
console.log(JSON.stringify({ mode, files: pending.map(row => ({ path: relative(root, row.path), sha256: row.hash })) }));
