import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal";
const rustPath = join(root, "🦀️.rs");
const jsonPath = join(root, "🧩️component", "🔣️.json");
const packPath = join(root, "🧩️component", "🛂️.descriptor.semio");
const [rust, text, pack] = await Promise.all([readFile(rustPath, "utf8"), readFile(jsonPath, "utf8"), readFile(packPath)]);
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/tap-engagement.json", "utf8"));
const tap = fixture.tap;
const dimensions = [
  ["majorRadius", "Major Thread Radius", "Außenradius des Gewindes", tap.majorRadius, 0.0015, 0.012, 0.0005],
  ["minorRadius", "Pilot Bore Radius", "Kernlochradius", tap.minorRadius, 0.001, 0.011, 0.0001],
  ["threadPitch", "Thread Pitch", "Gewindesteigung", tap.pitch, 0.00025, 0.003, 0.00005],
  ["tapDepth", "Tap Stroke", "Gewindebohrerhub", tap.strokeDepth, 0.004, 0.06, 0.001],
  ["tapLead", "Tap Lead Length", "Anschnittlänge", tap.leadLength, 0.00025, 0.012, 0.00025],
];
const rule = { id: "threadRadialForm", left: { operand: "parameter", id: "minorRadius" }, comparison: "atMost",
  right: { operand: "parameter", id: "majorRadius" }, factor: 0.999, margin: 0, severity: "error",
  message: { en: "The pilot bore must leave room for a thread profile.", de: "Das Kernloch muss Raum für ein Gewindeprofil lassen." } };
function replace(value, old, updated) {
  assert.equal(value.split(old).length, 2, old);
  return value.replace(old, updated);
}
function packed(value) {
  const b = Buffer.from(value);
  let length = b.length;
  const header = [];
  while (length >= 128) {
    header.push(length % 128 + 128);
    length = Math.floor(length / 128);
  }
  return Buffer.concat([Buffer.from([...header, length]), b]);
}
function payload(descriptor, key) {
  return descriptor[key].topicContributions.find(entry => typeof entry.payload?.machinesJson === "string").payload;
}

const descriptor = JSON.parse(text);
const oldCatalog = payload(descriptor, "contributions").machinesJson;
assert.equal(payload(descriptor, "manifest").machinesJson, oldCatalog);
const machines = JSON.parse(oldCatalog);
const capability = machines.find(entry => entry.id === "tappingMachine").capabilities.find(entry => entry.id === "tap");
const newRecipe = { recipe: "threadTap", minorRadius: "minorRadius", majorRadius: "majorRadius", pitch: "threadPitch",
  strokeDepth: "tapDepth", leadLength: "tapLead", requiredMaterial: "mildSteel" };
const apply = Bun.argv.includes("--apply");
if (capability.recipe.recipe === "threadTap") {
  assert.deepEqual(capability.recipe, newRecipe);
  assert(rust.includes("MeasureRecipe::ThreadTap"));
  console.log("Published tapping machine matches its declared thread tool");
  process.exit(0);
}
assert.deepEqual(capability.recipe, { recipe: "boreDrill", radius: "tapRadius", depth: "tapDepth" });
const former = capability.parameters;
capability.recipe = newRecipe;
capability.parameters = dimensions.map(([id, en, de, value, min, max, step]) => ({ id, label: { en, de }, value, unit: "length", min, max, step }));
capability.rules.unshift(rule);
for (const condition of capability.rules) {
  if (condition.right.operand === "parameter" && condition.right.id === "tapRadius") condition.right.id = "majorRadius";
}
const catalog = JSON.stringify(machines);
const quoted = JSON.stringify(oldCatalog);
assert.equal(text.split(quoted).length, 3);
const nextText = text.replaceAll(quoted, JSON.stringify(catalog));
const nextDescriptor = JSON.parse(nextText);
assert.equal(payload(nextDescriptor, "manifest").machinesJson, catalog);
assert.equal(payload(nextDescriptor, "contributions").machinesJson, catalog);
const oldBytes = packed(oldCatalog);
const at = pack.indexOf(oldBytes);
assert(at >= 0);
assert.equal(pack.indexOf(oldBytes, at + oldBytes.length), -1);
const nextPack = Buffer.concat([pack.subarray(0, at), packed(catalog), pack.subarray(at + oldBytes.length)]);
assert.equal(nextPack.indexOf(packed(catalog)), at);

const start = rust.indexOf('machine("tappingMachine"');
const end = rust.indexOf('\n        machine("', start + 1);
assert(start >= 0 && end > start);
let region = rust.slice(start, end);
region = replace(region, 'MeasureRecipe::BoreDrill { radius: s("tapRadius"), depth: s("tapDepth") },',
  'MeasureRecipe::ThreadTap { minor_radius: s("minorRadius"), major_radius: s("majorRadius"), pitch: s("threadPitch"), stroke_depth: s("tapDepth"), lead_length: s("tapLead"), required_material: StockMaterial::MildSteel },');
const renderLength = ({ id, label, value, min, max, step }) => 'length(' + JSON.stringify(id) + ', (' + JSON.stringify(label.en) + ', ' + JSON.stringify(label.de) + '), ' + [value, min, max, step].join(", ") + ')';
region = replace(region, former.map(renderLength).join(", "), capability.parameters.map(renderLength).join(", "));
region = region.replaceAll('"tapRadius"', '"majorRadius"');
region = replace(region, 'vec![error("remainingThickness"', 'vec![error("threadRadialForm", param("minorRadius"), AtMost, param("majorRadius"), 0.999, ("The pilot bore must leave room for a thread profile.", "Das Kernloch muss Raum für ein Gewindeprofil lassen.")), error("remainingThickness"');
const nextRust = rust.slice(0, start) + region + rust.slice(end);
if (apply) {
  assert.equal(await readFile(rustPath, "utf8"), rust);
  assert.equal(await readFile(jsonPath, "utf8"), text);
  assert.deepEqual(await readFile(packPath), pack);
  await writeFile(rustPath, nextRust);
  await writeFile(jsonPath, nextText);
  await writeFile(packPath, nextPack);
}
console.log((apply ? "Applied" : "Verified prospective") + " tapping machine recipe and binary descriptor");
