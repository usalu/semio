import assert from "node:assert/strict";
import { readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const inventory = readFileSync(new URL("./📓️cargo-media-lock-inventory.md", import.meta.url), "utf8");
const matching = inventory.split("## Locks containing semio-plugin-decl-media")[1].split("\n## ")[0];
const files = Array.from(matching.matchAll(/^- `([^`]+\/Cargo\.lock|Cargo\.lock)` → /gm), row => row[1]);
assert.equal(files.length, 186, "the inventoried consumer set has changed");

const media = "semio-plugin-decl-media";
const ingress = "semio-plugin-decl-media-ingress";
const prior = "semio-plugin-decl-original-media";
const obsoleteEdges = new Set([prior, "semio-framework-hash", "semio-framework-replication-command-ingress", "semio-framework-value-persistent"]);
const templates = ["✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock", "🌎️hub/Cargo.lock", "✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock"];
const packages = contents => Bun.TOML.parse(contents).package;
const blocks = contents => contents.split(/(?=^\[\[package\]\])/m);
const name = block => block.match(/^name = "([^"]+)"$/m)?.[1];
const source = readFileSync(templates[0], "utf8");
const row = blocks(source).find(block => name(block) === ingress);
assert.ok(row, "Cargo-generated path package");
const ingressPackage = packages(row)[0];
const parentDependencies = packages(source).find(pkg => pkg.name === media).dependencies;
for (const file of templates) {
  const cargo = packages(readFileSync(file, "utf8"));
  assert.deepEqual(cargo.find(pkg => pkg.name === ingress), ingressPackage, file);
  assert.deepEqual(cargo.find(pkg => pkg.name === media).dependencies, parentDependencies, file);
}

const pending = [];
const already = [];
const unexpected = [];
for (const file of files) {
  const contents = readFileSync(file, "utf8");
  const entries = packages(contents);
  const owners = entries.filter(pkg => pkg.name === media);
  const imported = entries.filter(pkg => pkg.name === ingress);
  const old = entries.filter(pkg => pkg.name === prior);
  if (owners.length !== 1 || owners[0].version !== "0.1.0" || old.length > 1 || imported.length > 1) {
    unexpected.push([file, "unexpected local package identity"]);
    continue;
  }
  const owner = owners[0];
  const wantedIngress = ["Cargo.lock", "✏️s/Cargo.lock"].includes(file) ? { ...ingressPackage, dependencies: [...ingressPackage.dependencies, "serde_json"] } : ingressPackage;
  if (!old.length && imported.length === 1 &&
      JSON.stringify(imported[0]) === JSON.stringify(wantedIngress) &&
      JSON.stringify(owner.dependencies) === JSON.stringify(parentDependencies)) {
    already.push(file);
    continue;
  }

  const newParent = [...new Set(owner.dependencies.filter(dependency => !obsoleteEdges.has(dependency)).concat(ingress))].sort();
  const nativeOwned = "semio-framework-value-native-owned";
  if (!newParent.includes(nativeOwned) && parentDependencies.includes(nativeOwned) &&
      entries.filter(pkg => pkg.name === nativeOwned && pkg.version === "0.1.0").length === 1) {
    newParent.push(nativeOwned);
    newParent.sort();
  }
  const previousOtherConsumers = entries.some(pkg => pkg.name !== media && pkg.dependencies?.includes(prior));
  const missing = ingressPackage.dependencies.filter(dep =>
    entries.filter(pkg => pkg.name === dep && pkg.version === "0.1.0").length !== 1,
  );
  if (file === "Cargo.lock" || previousOtherConsumers || imported.length || missing.length ||
      JSON.stringify(newParent) !== JSON.stringify(parentDependencies)) {
    unexpected.push([file, "requires independent Cargo lock resolution", missing]);
    continue;
  }

  const entriesText = blocks(contents).filter(block => name(block) !== prior);
  const parentIndex = entriesText.findIndex(block => name(block) === media);
  const insertIndex = entriesText.findIndex(block => (name(block) ?? "") > ingress);
  assert.ok(parentIndex > 0 && insertIndex > parentIndex, file);
  const parent = entriesText[parentIndex];
  const lineEnding = parent.includes("\r\n") ? "\r\n" : "\n";
  const lines = parent.split(lineEnding);
  const dependencyStart = lines.indexOf("dependencies = [");
  const dependencyEnd = lines.indexOf("]", dependencyStart);
  assert.ok(dependencyStart >= 0 && dependencyEnd > dependencyStart, file);
  lines.splice(dependencyStart + 1, dependencyEnd - dependencyStart - 1, ...newParent.map(value => ` "${value}",`));
  entriesText[parentIndex] = lines.join(lineEnding);
  entriesText.splice(insertIndex, 0, row.replaceAll("\n", lineEnding));
  const result = entriesText.join("");
  const after = packages(result);
  assert.equal(after.length, entries.length + 1 - old.length, file);
  assert.deepEqual(after.find(pkg => pkg.name === ingress), ingressPackage, file);
  assert.deepEqual(after.find(pkg => pkg.name === media).dependencies, parentDependencies, file);
  assert.ok(!after.some(pkg => pkg.name === prior), file);
  pending.push(file);
  if (process.argv.includes("--apply")) {
    const staging = fileURLToPath(new URL("./🗑️generated/.media-cargo-lock-stage", import.meta.url));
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

console.log(JSON.stringify({ checked: files.length, already: already.length, pending: pending.length, unexpected }, null, 2));
if (unexpected.length) process.exitCode = 2;
