import assert from "node:assert/strict";
import { readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const views = process.argv.includes("--views");
const inventoryPath = views ? "./🗑️generated/279-plugin-view-lock-inventory.txt" : "./🗑️generated/264-plugin-document-lock-inventory.txt";
const inventory = readFileSync(new URL(inventoryPath, import.meta.url), "utf8");
const files = inventory.split("\n").filter(line => line.endsWith("Cargo.lock"));
assert.equal(files.length, views ? 186 : 185, "unexpected package lock inventory");

const parentName = views ? "semio-plugin-decl-views" : "semio-plugin-document-media";
const scannerName = views ? "semio-plugin-window-transient" : "semio-os-history-head-receiving";
const addedEdges = views ? [scannerName] : [scannerName, "semio-plugin-media-artifact"];
const templateFiles = views ? [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️23/END-TO-END-TESTING-REFACTOR/w13-carrier-probe/Cargo.lock","✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock"] : ["✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock"];
const packages = contents => Bun.TOML.parse(contents).package;
const blocks = contents => contents.split(/(?=^\[\[package\]\])/m);
const name = block => block.match(/^name = "([^"]+)"$/m)?.[1];
const source = readFileSync(templateFiles[0], "utf8");
const template = packages(source);
const templateBlocks = new Map(blocks(source).map(block => [name(block), block]));
const parent = template.find(pkg => pkg.name === parentName);
const scanner = template.find(pkg => pkg.name === scannerName);
assert.ok(addedEdges.every(name => parent.dependencies.includes(name)));
for (const file of templateFiles) {
  const resolved = packages(readFileSync(file, "utf8"));
  assert.deepEqual(resolved.find(pkg => pkg.name === scannerName), scanner, file);
  assert.ok(resolved.find(pkg => pkg.name === parentName).dependencies.includes(scannerName), file);
}

const pending = [];
const already = [];
const unexpected = [];
const inserted = new Map();
for (const file of files) {
  const contents = readFileSync(file, "utf8");
  const entries = packages(contents);
  const owners = entries.filter(pkg => pkg.name === parentName);
  if (owners.length !== 1 || owners[0].version !== parent.version) {
    unexpected.push([file, "unexpected document owner identity"]);
    continue;
  }

  const dependencyNames = [...new Set(owners[0].dependencies.concat(addedEdges))].sort();
  const added = new Map();
  function requirePackage(dependency) {
    const [name, version] = dependency.split(" ");
    const present = entries.filter(pkg => pkg.name === name && (!version || pkg.version === version));
    if (present.length === 1 || added.has(name)) return;
    if (present.length > 1 || version) throw Error(`ambiguous or unavailable version ${dependency}`);
    const candidates = template.filter(pkg => pkg.name === name);
    if (candidates.length !== 1) throw Error(`missing authoritative local package ${dependency}`);
    const candidate = candidates[0];
    if (candidate.source || candidate.checksum || candidate.version !== "0.1.0") {
      throw Error(`requires a registry resolution for ${dependency}`);
    }
    added.set(name, candidate);
    for (const required of candidate.dependencies ?? []) requirePackage(required);
  }

  try {
    for (const edge of addedEdges) requirePackage(edge);
  } catch (error) {
    unexpected.push([file, error.message]);
    continue;
  }
  if (!added.size && JSON.stringify(dependencyNames) === JSON.stringify(owners[0].dependencies)) {
    already.push(file);
    continue;
  }

  const entriesText = blocks(contents);
  const parentIndex = entriesText.findIndex(block => name(block) === parentName);
  const parentBlock = entriesText[parentIndex];
  const lineEnding = parentBlock.includes("\r\n") ? "\r\n" : "\n";
  const lines = parentBlock.split(lineEnding);
  const dependencyStart = lines.indexOf("dependencies = [");
  const dependencyEnd = lines.indexOf("]", dependencyStart);
  assert.ok(dependencyStart >= 0 && dependencyEnd > dependencyStart, file);
  lines.splice(dependencyStart + 1, dependencyEnd - dependencyStart - 1, ...dependencyNames.map(dependency => ` "${dependency}",`));
  entriesText[parentIndex] = lines.join(lineEnding);
  for (const [localName] of added) {
    const insertIndex = entriesText.findIndex(block => (name(block) ?? "") > localName);
    assert.ok(insertIndex > 0, file);
    entriesText.splice(insertIndex, 0, templateBlocks.get(localName).replaceAll("\n", lineEnding));
    inserted.set(localName, (inserted.get(localName) ?? 0) + 1);
  }
  const result = entriesText.join("");
  const after = packages(result);
  assert.equal(after.length, entries.length + added.size, file);
  assert.deepEqual(after.find(pkg => pkg.name === parentName).dependencies, dependencyNames, file);
  for (const [localName, expected] of added) assert.deepEqual(after.find(pkg => pkg.name === localName), expected, file);

  pending.push(file);
  if (process.argv.includes("--apply")) {
    const staging = fileURLToPath(new URL("./🗑️generated/.document-head-cargo-lock-stage", import.meta.url));
    assert.equal(readFileSync(file, "utf8"), contents, `${file} changed concurrently`);
    writeFileSync(staging, result, { flag: "wx", mode: statSync(file).mode });
    try {
      assert.equal(readFileSync(file, "utf8"), contents, `${file} changed concurrently`);
      renameSync(staging, file);
    } catch (error) {
      console.error("Lock change interrupted. The uninstalled stage is in the ticket generated folder.");
      throw error;
    }
  }
}

console.log(JSON.stringify({ checked: files.length, already: already.length, pending: pending.length, pendingFiles: pending.slice(0, 10), inserted: Object.fromEntries(inserted), unexpected }, null, 2));
if (unexpected.length) process.exitCode = 2;
else if (pending.length && !process.argv.includes("--apply")) process.exitCode = 1;
