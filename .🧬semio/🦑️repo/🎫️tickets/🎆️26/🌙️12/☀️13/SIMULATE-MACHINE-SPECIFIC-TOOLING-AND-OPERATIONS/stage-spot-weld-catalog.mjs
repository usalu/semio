import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal";
const sourcePath = join(root, "🦀️.rs");
const jsonPath = join(root, "🧩️component", "🔣️.json");
const packPath = join(root, "🧩️component", "🛂️.descriptor.semio");
const [before, beforeText, beforePack] = await Promise.all([readFile(sourcePath, "utf8"), readFile(jsonPath, "utf8"), readFile(packPath)]);
const descriptor = JSON.parse(beforeText);
const payload = key => descriptor[key].topicContributions.find(entry => typeof entry.payload?.machinesJson === "string").payload;
const original = payload("contributions").machinesJson;
assert.equal(payload("manifest").machinesJson, original);
const catalog = JSON.parse(original);
const machine = catalog.find(entry => entry.id === "spotWelder");
const cap = machine.capabilities.find(entry => entry.id === "spotWeld");
assert.deepEqual(cap.recipe, { recipe: "sphereAttach", radius: "nuggetRadius" });

const sizes = [
  ["electrodeRadius", "Electrode Radius", "Elektrodenradius", 0.006, 0.002, 0.012, 0.0005],
  ["lowerPenetration", "Lower Penetration", "Untere Einbrandtiefe", 0.0006, 0.0001, 0.003, 0.0001],
  ["upperPenetration", "Upper Penetration", "Obere Einbrandtiefe", 0.0008, 0.0001, 0.003, 0.0001],
  ["stroke", "Electrode Stroke", "Elektrodenhub", 0.01, 0.001, 0.06, 0.001],
  ["maxStack", "Rated Stack", "Nennpaketdicke", 0.004, 0.001, 0.006, 0.0005],
];
const dimensions = sizes.map(([id, en, de, value, min, max, step]) => ({ id, label: { en, de }, value, unit: "length", min, max, step }));
const keys = ["electrodeRadius", "nuggetRadius", "lowerPenetration", "upperPenetration", "stroke", "maxStack", "throatReach"];
cap.recipe = { recipe: "spotWeld", ...Object.fromEntries(keys.map(key => [key, key === "throatReach" ? "throatDepth" : key])) };
cap.parameters.push(...dimensions);
const originalRules = cap.rules.map(rule => rule.id);
assert(originalRules.includes("throat"));
cap.rules = cap.rules.filter(rule => rule.id !== "throat");
cap.duration.secondsPerCubicMeter = 0;
const canonical = JSON.stringify(catalog);
const replace = (text, old, updated) => {
  assert.equal(text.split(old).length, 2, old);
  return text.replace(old, updated);
};

const start = before.indexOf('        machine("spotWelder"');
const end = before.indexOf('        machine("pressBrake"', start);
assert(start >= 0 && end > start);
let source = before.slice(start, end);
const snake = key => key.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
source = replace(source, 'MeasureRecipe::SphereAttach { radius: s("nuggetRadius") }',
  'MeasureRecipe::SpotWeld { ' + keys.map(key => snake(key) + ': s("' + cap.recipe[key] + '")').join(", ") + ' }');
const from = 'length("throatDepth", ("Throat Depth", "Ausladung"), 0.5, 0.1, 1.0, 0.05)';
const args = ({ id, label, value, min, max, step }) => 'length(' + JSON.stringify(id) + ', (' + JSON.stringify(label.en) + ', ' + JSON.stringify(label.de) + '), ' + [value, min, max, step].join(", ") + ')';
source = replace(source, from, from + ", " + dimensions.map(args).join(", "));
source = replace(source, 'error("throat", stock(Depth), AtMost, param("throatDepth"), 1.0, TOO_DEEP), ', "");
source = replace(source, "(20.0, 5.0e7)", "(20.0, 0.0)");
source = before.slice(0, start) + source + before.slice(end);

const pack = value => {
  const b = Buffer.from(value);
  let length = b.length;
  const header = [];
  while (length >= 128) {
    header.push(length % 128 + 128);
    length = Math.floor(length / 128);
  }
  return Buffer.concat([Buffer.from([...header, length]), b]);
};
assert.equal(beforeText.split(JSON.stringify(original)).length, 3);
const afterText = beforeText.replaceAll(JSON.stringify(original), JSON.stringify(canonical));
const existing = pack(original);
const at = beforePack.indexOf(existing);
assert(at >= 0 && beforePack.indexOf(existing, at + existing.length) === -1);
const afterPack = Buffer.concat([beforePack.subarray(0, at), pack(canonical), beforePack.subarray(at + existing.length)]);
assert.equal(afterPack.indexOf(pack(canonical)), at);

const files = [[sourcePath, before, source], [jsonPath, beforeText, afterText], [packPath, beforePack, afterPack]];
const apply = Bun.argv.includes("--apply");
if (apply) {
  for (const [file, old] of files) assert.deepEqual(await readFile(file, typeof old === "string" ? "utf8" : undefined), old);
  for (const [file, old, updated] of files) {
    assert.deepEqual(await readFile(file, typeof old === "string" ? "utf8" : undefined), old);
    await writeFile(file, updated);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " resistance spot welder in the Rust, JSON and packed catalogue");
