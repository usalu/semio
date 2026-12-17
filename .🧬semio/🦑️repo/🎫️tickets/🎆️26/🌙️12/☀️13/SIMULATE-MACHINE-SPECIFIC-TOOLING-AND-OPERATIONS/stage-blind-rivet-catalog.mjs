import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal";
const files = [join(root, "🦀️.rs"), join(root, "🧩️component", "🔣️.json"), join(root, "🧩️component", "🛂️.descriptor.semio")];
const [before, beforeText, beforePack] = await Promise.all(files.map((file, i) => readFile(file, i < 2 ? "utf8" : undefined)));
const descriptor = JSON.parse(beforeText);
const payload = key => descriptor[key].topicContributions.find(entry => typeof entry.payload?.machinesJson === "string").payload;
const original = payload("contributions").machinesJson;
assert.equal(payload("manifest").machinesJson, original);
const catalog = JSON.parse(original);
const cap = catalog.find(entry => entry.id === "rivetGun").capabilities.find(entry => entry.id === "blindRivet");
assert.deepEqual(cap.recipe, { recipe: "cylinderAttach", radius: "rivetRadius", length: "rivetLength" });

const sizes = [
  ["mandrelRadius", "Mandrel Radius", "Dornradius", 0.00125, 0.0005, 0.003, 0.00005],
  ["minGrip", "Minimum Grip", "Mindestklemmlänge", 0.001, 0.0005, 0.01, 0.0005],
  ["maxGrip", "Maximum Grip", "Maximale Klemmlänge", 0.0096, 0.001, 0.025, 0.0001],
  ["minRadialClearance", "Minimum Radial Clearance", "Minimales Radialspiel", 0.00005, 0.00002, 0.0005, 0.00001],
  ["maxRadialClearance", "Maximum Radial Clearance", "Maximales Radialspiel", 0.0002, 0.00005, 0.001, 0.00001],
  ["headRadius", "Factory Head Radius", "Setzkopfradius", 0.00475, 0.002, 0.015, 0.00005],
  ["headHeight", "Factory Head Height", "Setzkopfhöhe", 0.001, 0.0005, 0.004, 0.0001],
  ["upsetRadius", "Blind Head Radius", "Schließkopfradius", 0.0038, 0.0015, 0.012, 0.0001],
  ["upsetHeight", "Blind Head Height", "Schließkopfhöhe", 0.002, 0.0005, 0.01, 0.0005],
  ["noseRadius", "Nose Radius", "Mundstückradius", 0.005, 0.0025, 0.02, 0.0005],
  ["noseLength", "Nose Length", "Mundstücklänge", 0.018, 0.005, 0.05, 0.001],
];
const dimensions = sizes.map(([id, en, de, value, min, max, step]) => ({ id, label: { en, de }, value, unit: "length", min, max, step }));
const keys = ["shankRadius", "bodyLength", ...sizes.map(row => row[0])];
cap.recipe = { recipe: "blindRivet", ...Object.fromEntries(keys.map(key => [key, { shankRadius: "rivetRadius", bodyLength: "rivetLength" }[key] ?? key])) };
cap.parameters.push(...dimensions);
const originalRules = cap.rules.map(rule => rule.id);
assert(originalRules.includes("gripRange"));
cap.rules = cap.rules.filter(rule => rule.id !== "gripRange");
cap.duration.secondsPerCubicMeter = 0;
const canonical = JSON.stringify(catalog);
const replace = (text, old, updated) => {
  assert.equal(text.split(old).length, 2, old);
  return text.replace(old, updated);
};

const start = before.indexOf('        machine("rivetGun"');
const end = before.indexOf('        machine("abrasiveWaterjet"', start);
assert(start >= 0 && end > start);
let source = before.slice(start, end);
const snake = key => key.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
source = replace(source, 'MeasureRecipe::CylinderAttach { radius: s("rivetRadius"), length: s("rivetLength") }',
  'MeasureRecipe::BlindRivet { ' + keys.map(key => snake(key) + ': s("' + cap.recipe[key] + '")').join(", ") + ' }');
const from = 'length("rivetLength", ("Rivet Length", "Nietlänge"), 0.012, 0.006, 0.03, 0.001)';
const args = ({ id, label, value, min, max, step }) => 'length(' + JSON.stringify(id) + ', (' + JSON.stringify(label.en) + ', ' + JSON.stringify(label.de) + '), ' + [value, min, max, step].join(", ") + ')';
source = replace(source, from, from + ", " + dimensions.map(args).join(", "));
const wrongGrip = source.match(/, error\("gripRange".+?(?=\)\])/);
assert(wrongGrip);
source = replace(source, wrongGrip[0] + ")", "");
source = replace(source, "(15.0, 2.0e7)", "(15.0, 0.0)");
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

const oldValues = [before, beforeText, beforePack];
const newValues = [source, afterText, afterPack];
const apply = Bun.argv.includes("--apply");
if (apply) {
  for (const [i, file] of files.entries()) assert.deepEqual(await readFile(file, i < 2 ? "utf8" : undefined), oldValues[i]);
  for (const [i, file] of files.entries()) {
    assert.deepEqual(await readFile(file, i < 2 ? "utf8" : undefined), oldValues[i]);
    await writeFile(file, newValues[i]);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " blind rivet gun in the Rust, JSON and packed catalogue");
