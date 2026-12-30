/** 📌 Installs the verified IFC prototype overlays with bounded rollback. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { createHash } = require("node:crypto");

const [directoryArgument, subsetArgument, planDigest] = process.argv.slice(2);
const directory = path.resolve(directoryArgument);
const subset = path.resolve(subsetArgument);
assert.equal(fs.realpathSync(directory), directory);
assert.equal(fs.realpathSync(subset), subset);
const expected = new Map([
  ["🧪️prototype/app.ts", "da87c00513d37cae630240dacd7294d3196d0b4584a889227e1833401434c9dd"],
  ["🧬️schema/🏗️authoring/wall.ts", "aa721ba5e403c94861bf3bb1998ec266f7f67490f10c5e6ccd6598fe0a99ab17"],
  ["🧪️prototype/material-panel.ts", "89d28f705b082469264c349428ed295f5a04f58fb67d4232a66b8aed74ed4457"],
  ["🧪️prototype/material-inspector.ts", "00b446073b594d0c021d92adf77224e1add5339833a50260e92c82409d63b4c3"],
  ["🧪️prototype/material-authoring.ts", "a4d617107adf18c572be525c4232a10ff8438d12c5395dc3d45054ceb470e897"],
  ["🧪️prototype/delete-occurrence.ts", "9d3935aff04cf5ba8f53cfd2277a9e113663e40729ce61a2f5059abb472e076b"],
  ["🧪️prototype/index.html", "2092cdaff35845d99cdc1761b4f35226494255732ec21bf132af1c071050c530"],
]);
const digest = value => createHash("sha256").update(value).digest("hex");
const planBytes = fs.readFileSync(path.join(directory, "plan.json"));
if (planDigest !== undefined) assert.equal(digest(planBytes), planDigest);
const plan = JSON.parse(planBytes.toString("utf8"));
const slabInspection = "🧪️prototype/slab-opening.ts";
const slabCut = "🧪️prototype/slab-cut.ts";
const draftHistory = "🧪️prototype/draft-history.ts";
const narrowScopes = new Map([
  ["--beam-only", ["🧪️prototype/app.ts", "🧬️schema/🏗️authoring/wall.ts", "🧪️prototype/index.html"]],
  ["--beam-duplicate-only", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts"]],
  ["--beam-section-only", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts", "🧪️prototype/extrusion.ts", "🧪️prototype/index.html"]],
  ["--column-duplicate-after-axis-pair", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts", "🧪️prototype/extrusion.ts"]],
  ["--slab-dimensions-after-duplicate", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts"]],
  ["--wall-dimensions-and-fit-after-slab-dimensions", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts", "🧪️prototype/extrusion.ts", "🧪️prototype/viewport-input.ts"]],
  ["--localized-controls-after-wall-dimensions", ["🧪️prototype/app.ts", "🧪️prototype/index.html"]],
  ["--column-material-after-axis-pair", ["🧪️prototype/extrusion.ts"]],
  ["--axis-pair-combined", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts", "🧪️prototype/extrusion.ts", "🧪️prototype/index.html", "🧪️prototype/edition.ts", "🧪️prototype/edition-worker.ts"]],
  ["--axis-pair-after-yaw", ["🧪️prototype/extrusion.ts"]],
  ["--yaw-combined", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts", "🧪️prototype/extrusion.ts", "🧪️prototype/index.html", "🧪️prototype/edition.ts", "🧪️prototype/edition-worker.ts"]],
  ["--yaw-after-column", ["🧪️prototype/extrusion.ts"]],
  ["--column-combined", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts", "🧪️prototype/extrusion.ts", "🧪️prototype/index.html", "🧪️prototype/edition.ts", "🧪️prototype/edition-worker.ts"]],
  ["--column-after-inspector", ["🧪️prototype/app.ts", "🧪️prototype/extrusion.ts"]],
  ["--inspector-combined", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts", "🧪️prototype/extrusion.ts", "🧪️prototype/index.html", "🧪️prototype/edition.ts", "🧪️prototype/edition-worker.ts"]],
  ["--inspector-after-global-id", ["🧪️prototype/app.ts", "🧪️prototype/index.html"]],
  ["--global-id-combined", ["🧪️prototype/app.ts", "🧪️prototype/duplicate-wall.ts", "🧪️prototype/extrusion.ts", "🧪️prototype/index.html", "🧪️prototype/edition.ts", "🧪️prototype/edition-worker.ts"]],
  ["--global-id-after-section", ["🧪️prototype/app.ts", "🧪️prototype/edition.ts", "🧪️prototype/edition-worker.ts"]],
]);
const selectedScopes = [...narrowScopes.keys()].filter(option => process.argv.includes(option));
assert.ok(selectedScopes.length <= 1);
const scope = narrowScopes.get(selectedScopes[0]);
const createPaths = new Set(scope ? [] : [slabInspection, slabCut]);
if (scope) {
  assert.ok(!process.argv.includes("--with-triangulation"));
  assert.match(planDigest ?? "", /^[0-9a-f]{64}$/);
  expected.clear();
  for (const file of scope) expected.set(file, null);
  assert.equal(plan.length, expected.size);
}
if (process.argv.includes("--with-triangulation")) {
  assert.match(planDigest ?? "", /^[0-9a-f]{64}$/);
  expected.set("🚪️io/geometry.ts", null);
  expected.set("🚪️io/geometry/triangulated.ts", null);
  assert.equal(plan.length, expected.size + 4);
}
const includesDraftHistory = plan.length === expected.size + 4;
if (includesDraftHistory) {
  assert.match(planDigest ?? "", /^[0-9a-f]{64}$/);
  expected.set("🧪️prototype/draft-store.ts", null);
  createPaths.add(draftHistory);
} else {
  assert.ok(plan.length >= expected.size && plan.length <= expected.size + createPaths.size);
}
const absent = file => {
  try { fs.lstatSync(file); assert.fail(`target exists: ${file}`); }
  catch (error) { if (error.code !== "ENOENT") throw error; }
};
const created = new Set();
const prepared = plan.map((item, index) => {
  const target = path.resolve(item.file), relative = path.relative(subset, target).split(path.sep).join("/");
  const create = item.op === "create";
  if (create) {
    assert.ok(createPaths.has(relative));
    assert.ok(!created.has(relative));
    assert.equal(item.from, null);
    assert.match(planDigest ?? "", /^[0-9a-f]{64}$/);
    created.add(relative);
    const parent = path.dirname(target), next = path.join(directory, index + ".proposed");
    assert.ok(target.length <= 256 && next.length <= 256);
    assert.equal(fs.realpathSync(parent), parent);
    assert.ok(fs.lstatSync(parent).isDirectory() && fs.lstatSync(next).isFile());
    assert.equal(fs.realpathSync(next), next);
    absent(target);
    const bytes = fs.readFileSync(next), status = fs.lstatSync(next);
    assert.equal(bytes.length, item.bytes, relative);
    assert.equal(digest(bytes), item.to, relative);
    assert.equal(status.dev, fs.statSync(parent).dev, relative);
    return { ...item, target, next, relative, status };
  }
  assert.ok(item.op === undefined || item.op === "replace");
  if (planDigest === undefined) assert.equal(expected.get(relative), item.to, relative);
  assert.ok(expected.delete(relative));
  const history = path.join(directory, index + ".original"), next = path.join(directory, index + ".proposed");
  for (const file of [target, history, next]) {
    assert.ok(file.length <= 256 && fs.lstatSync(file).isFile(), file);
    assert.equal(fs.realpathSync(file), file);
  }
  assert.equal(digest(fs.readFileSync(history)), item.from, relative);
  const bytes = fs.readFileSync(next);
  assert.equal(bytes.length, item.bytes, relative);
  assert.equal(digest(bytes), item.to, relative);
  const status = fs.statSync(target);
  assert.equal(digest(fs.readFileSync(target)), item.from, relative);
  assert.equal(status.dev, fs.statSync(next).dev, relative);
  return { ...item, target, history, next, relative, status };
});
assert.equal(expected.size, 0);
assert.ok(!created.has(slabCut) || created.has(slabInspection));
if (includesDraftHistory) assert.deepEqual(created, createPaths);
const writes = prepared.filter(item => item.from !== item.to).sort((a,b) => Number(b.op === "create") - Number(a.op === "create"));
if (process.argv.includes("--verify-only")) {
  console.log(JSON.stringify({ files: writes.map(item => item.relative), verified: true, applied: false }));
  process.exit(0);
}
const completed = [];
try {
  for (const item of writes) {
    if (item.op === "create") {
      assert.equal(fs.realpathSync(path.dirname(item.target)), path.dirname(item.target));
      const current = fs.lstatSync(item.next);
      assert.ok(current.isFile() && current.dev === item.status.dev && current.ino === item.status.ino, item.relative);
      const bytes = fs.readFileSync(item.next);
      assert.equal(digest(bytes), item.to, item.relative);
      const scratch = fs.mkdtempSync(path.join(directory, ".publish-"));
      const staged = path.join(scratch, "source");
      try {
        assert.ok(staged.length <= 256, staged);
        fs.writeFileSync(staged, bytes, { flag: "wx", mode: current.mode & 0o777 });
        item.installed = fs.lstatSync(staged);
        assert.equal(fs.realpathSync(path.dirname(item.target)), path.dirname(item.target));
        absent(item.target);
        fs.linkSync(staged, item.target);
        completed.push(item);
      } finally {
        fs.rmSync(staged, { force: true });
        fs.rmdirSync(scratch);
      }
      continue;
    }
    const current = fs.lstatSync(item.target);
    assert.ok(current.isFile() && current.dev === item.status.dev && current.ino === item.status.ino, item.relative);
    assert.equal(digest(fs.readFileSync(item.target)), item.from, item.relative);
    fs.chmodSync(item.next, item.status.mode & 0o777);
    fs.renameSync(item.next, item.target);
    item.installed = fs.lstatSync(item.target);
    completed.push(item);
  }
  for (const item of completed) assert.equal(digest(fs.readFileSync(item.target)), item.to, item.relative);
} catch (error) {
  const failures = [];
  for (const item of completed.reverse()) {
    try {
      const current = fs.lstatSync(item.target);
      const owner = item.installed;
      assert.ok(current.isFile() && current.dev === owner.dev && current.ino === owner.ino, item.relative);
      assert.equal(digest(fs.readFileSync(item.target)), item.to, item.relative);
      if (item.op === "create") { fs.unlinkSync(item.target); continue; }
      fs.copyFileSync(item.history, item.next, fs.constants.COPYFILE_EXCL);
      fs.chmodSync(item.next, item.status.mode & 0o777);
      fs.renameSync(item.next, item.target);
    } catch (failure) { failures.push(failure); }
  }
  if (failures.length) throw new AggregateError([error, ...failures], "IFC activation and rollback failed");
  throw error;
}
console.log(JSON.stringify({ files: completed.map(item => item.relative), verified: true }));
