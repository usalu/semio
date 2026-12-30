import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { chmodSync, linkSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, unlinkSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const digest = (body: string | Buffer) => createHash("sha256").update(body).digest("hex");
const directory = resolve(import.meta.dirname, "🗑️generated");
const [receiptName, expectedPin, moduleName, mode] = process.argv.slice(2);
assert.match(receiptName ?? "", /^ifc-(?:earlier-(?:property-[a-z-]+|(?:scalar|text)-r[0-9]+)|revolve-r[0-9]+-v[0-9]+|diagnostic-navigation-r[0-9]+(?:-v[0-9]+)?|interchange-safety-r[0-9]+|standalone-r[0-9]+)-plan\.json$/u);
assert.match(expectedPin ?? "", /^[0-9a-f]{64}$/u);
assert.match(moduleName ?? "", /^ifc-(?:earlier-(?:property-[a-z0-9-]+|(?:scalar|text)-portable)|revolve-portable|diagnostic-navigation-portable|interchange-safety-portable|standalone-r164-portable|standalone-r165-portable|standalone-r166-portable|standalone-r167-portable|standalone-r168-portable|standalone-r169-portable|standalone-r170-portable)\.ts$/u);
assert.ok(mode === undefined || mode === "--apply");
const receiptBytes = readFileSync(join(directory, receiptName!));
assert.equal(digest(receiptBytes), expectedPin);
const receipt = JSON.parse(receiptBytes.toString("utf8"));
assert.equal(receipt.version, 1);
assert.ok(receipt.scope === "earlier-property-read-only" || receipt.scope === "earlier-property-private-label" || receipt.scope === "earlier-property-private-scalar" || receipt.scope === "earlier-property-private-text" || receipt.scope === "ifc4x3-partial-revolve-preview" || receipt.scope === "ifc-diagnostic-entity-navigation" || receipt.scope === "ifc-standalone-interchange-safety" || receipt.scope === "ifc-standalone-navigation-interchange" || receipt.scope === "ifc-standalone-selection-and-revolve" || receipt.scope === "ifc-standalone-drafts-and-diagnostic-replay" || receipt.scope === "ifc-standalone-specialized-drafts" || receipt.scope === "ifc-standalone-replacement-and-polygonal-types" || receipt.scope === "ifc-standalone-fitted-latest-frames" || receipt.scope === "ifc-standalone-inspector-unload");
for(const [scope,owner] of [["ifc4x3-partial-revolve-preview","ifc-revolve-portable.ts"],["ifc-diagnostic-entity-navigation","ifc-diagnostic-navigation-portable.ts"],["ifc-standalone-interchange-safety","ifc-interchange-safety-portable.ts"],["ifc-standalone-navigation-interchange","ifc-standalone-r164-portable.ts"],["ifc-standalone-selection-and-revolve","ifc-standalone-r165-portable.ts"],["ifc-standalone-drafts-and-diagnostic-replay","ifc-standalone-r166-portable.ts"],["ifc-standalone-specialized-drafts","ifc-standalone-r167-portable.ts"],["ifc-standalone-replacement-and-polygonal-types","ifc-standalone-r168-portable.ts"],["ifc-standalone-fitted-latest-frames","ifc-standalone-r169-portable.ts"],["ifc-standalone-inspector-unload","ifc-standalone-r170-portable.ts"]]) assert.equal(receipt.scope === scope, moduleName === owner);
const module = await import(pathToFileURL(join(import.meta.dirname, moduleName!)).href);
const plan = module.plan as { file: string; before: string | null; after: string; bytes: number }[];
const updates = module.updates as ReadonlyMap<string, string>;
assert.deepEqual(receipt.files, plan);
assert.equal(updates.size, plan.length);

const root = process.cwd();
const artifact = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/";
function verifyPath(path: string) {
  const local = relative(root, path);
  assert.ok(!isAbsolute(local) && !local.startsWith(".." + sep));
  let part = root;
  for (const name of local.split(sep)) {
    part = join(part, name);
    assert.ok(!lstatSync(part, { throwIfNoEntry: false })?.isSymbolicLink(), "Symbolic link in source path");
  }
}

const items = plan.map(entry => {
  assert.ok(entry.file.startsWith(artifact));
  const path = resolve(root, entry.file);
  assert.ok(path.length <= 256, "Source path exceeds the portability limit");
  verifyPath(path);
  const old = lstatSync(path, { throwIfNoEntry: false });
  assert.ok(!old || old.isFile());
  const before = old ? readFileSync(path) : undefined;
  assert.equal(before ? digest(before) : null, entry.before);
  const source = updates.get(path);
  assert.ok(source !== undefined);
  const after = Buffer.from(source);
  assert.equal(digest(after), entry.after);
  assert.equal(after.length, entry.bytes);
  return { path, old, before, after, entry };
});

const verification = ({ path, entry }: (typeof items)[number]) => {
  verifyPath(path);
  const stat = lstatSync(path, { throwIfNoEntry: false });
  assert.ok(!stat || stat.isFile());
  assert.equal(stat ? digest(readFileSync(path)) : null, entry.before);
};

if (mode === "--apply") {
  const staged = mkdtempSync(join(directory, "property-install-"));
  const installed: number[] = [];
  try {
    for (const [index, item] of items.entries()) {
      writeFileSync(join(staged, index + "-next"), item.after, { flag: "wx" });
      if (item.before) {
        writeFileSync(join(staged, index + "-prior"), item.before, { flag: "wx" });
        chmodSync(join(staged, index + "-next"), item.old!.mode & 0o777);
        chmodSync(join(staged, index + "-prior"), item.old!.mode & 0o777);
      }
    }
    for (const item of items) verification(item);
    for (const [index, item] of items.entries()) {
      verification(item);
      const source = join(staged, index + "-next");
      if (item.before) renameSync(source, item.path);
      else {
        mkdirSync(dirname(item.path), { recursive: true });
        verifyPath(item.path);
        linkSync(source, item.path);
      }
      installed.push(index);
    }
    for (const item of items) assert.equal(digest(readFileSync(item.path)), item.entry.after);
  } catch (failure) {
    for (const index of installed.reverse()) {
      const item = items[index]!;
      if (!lstatSync(item.path, { throwIfNoEntry: false })?.isFile() || digest(readFileSync(item.path)) !== item.entry.after) continue;
      if (item.before) renameSync(join(staged, index + "-prior"), item.path);
      else unlinkSync(item.path);
    }
    throw failure;
  } finally {
    rmSync(staged, { recursive: true, force: true });
  }
}
console.log(JSON.stringify({ plan: expectedPin, installed: mode === "--apply", count: items.length }));
