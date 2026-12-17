import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions";
const specs = [
  { extension: "🔩️metal", machine: "magDrill", capability: "annularCut", radius: "cutterRadius", diameter: "cutterDiameter", stroke: "cutterLength",
    requiredMaterial: "mildSteel", rustMaterial: "MildSteel", labels: ["Cutter Diameter", "Kernbohrerdurchmesser"], ratios: [6, 12, 1.5, 3], wall: [0.002, 0.001, 0.005, 0.0005] },
  { extension: "🧱️concrete", machine: "coreDrill", capability: "core", radius: "bitRadius", diameter: "bitDiameter", stroke: "coreLength",
    requiredMaterial: "concrete", rustMaterial: "Concrete", labels: ["Bit Diameter", "Bohrkronendurchmesser"], ratios: [20, 40, 2, 3], wall: [0.003, 0.0015, 0.008, 0.0005] },
];
const wallSeverity = "error";
const wallLabel = ["Cutter Wall", "Schneidenwand"];
const wallMessage = ["The cutter wall must leave room for a retained core.", "Die Schneidenwand muss Platz für einen Kern lassen."];
const edited = [];
const text = ([en, de]) => ({ en, de });

function packedLength(length) {
  const bytes = [];
  while (length >= 128) {
    bytes.push((length % 128) + 128);
    length = Math.floor(length / 128);
  }
  return Buffer.from([...bytes, length]);
}
function packedString(value) {
  const bytes = Buffer.from(value);
  return Buffer.concat([packedLength(bytes.length), bytes]);
}
function catalogField(descriptor, key) {
  const contribution = descriptor[key].topicContributions.find(entry => typeof entry.payload?.machinesJson === "string");
  assert(contribution);
  return contribution.payload;
}
function replace(source, anchor, next) {
  assert.equal(source.split(anchor).length, 2, anchor);
  return source.replace(anchor, next);
}

for (const spec of specs) {
  const { extension, machine, capability, radius, diameter, stroke, requiredMaterial, rustMaterial, labels, ratios, wall } = spec;
  const sourcePath = join(root, extension, "🦀️.rs");
  const component = join(root, extension, "🧩️component");
  const jsonPath = join(component, "🔣️.json");
  const packPath = join(component, "🛂️.descriptor.semio");
  const [rust, descriptorText, pack] = await Promise.all([readFile(sourcePath, "utf8"), readFile(jsonPath, "utf8"), readFile(packPath)]);
  const descriptor = JSON.parse(descriptorText);
  const oldCatalog = catalogField(descriptor, "contributions").machinesJson;
  assert.equal(catalogField(descriptor, "manifest").machinesJson, oldCatalog);
  const catalog = JSON.parse(oldCatalog);
  const configured = catalog.find(entry => entry.id === machine).capabilities.find(entry => entry.id === capability);
  const installed = configured.recipe.recipe === "annularDrill";
  const recipe = { recipe: "annularDrill", diameter, wallThickness: "wallThickness", strokeDepth: stroke, requiredMaterial };
  const expectedRule = { id: "cutterWall", left: { operand: "parameter", id: "wallThickness" }, comparison: "atMost",
    right: { operand: "parameter", id: diameter }, factor: 0.49, margin: 0, severity: wallSeverity, message: text(wallMessage) };
  const [value, min, max, step] = wall;
  const wallParameter = { id: "wallThickness", label: text(wallLabel), value, unit: "length", min, max, step };
  if (installed) {
    assert.deepEqual(configured.recipe, recipe);
    assert.deepEqual(configured.parameters.find(p => p.id === "wallThickness"), wallParameter);
    assert.deepEqual(configured.rules.find(rule => rule.id === "cutterWall"), expectedRule);
    assert(rust.includes("MeasureRecipe::AnnularDrill"));
    continue;
  }
  assert.deepEqual(configured.recipe, { recipe: "boreDrill", radius, depth: stroke });
  const oldRadius = configured.parameters.find(parameter => parameter.id === radius);
  assert(oldRadius);
  const geometry = [oldRadius.value, oldRadius.min, oldRadius.max, oldRadius.step];
  const doubled = geometry.map(n => n * 2);
  const newDiameter = { ...oldRadius, id: diameter, label: text(labels), value: doubled[0], min: doubled[1], max: doubled[2], step: doubled[3] };
  configured.recipe = recipe;
  configured.parameters.splice(configured.parameters.indexOf(oldRadius), 1, newDiameter, wallParameter);
  configured.rules.unshift(expectedRule);
  const radialRules = configured.rules.filter(rule => rule.right.operand === "parameter" && rule.right.id === radius);
  assert.deepEqual(radialRules.map(rule => rule.factor), ratios);
  for (const rule of radialRules) {
    rule.right.id = diameter;
    rule.factor /= 2;
  }
  const nextCatalog = JSON.stringify(catalog);
  const quoted = JSON.stringify(oldCatalog);
  assert.equal(descriptorText.split(quoted).length, 3);
  const nextDescriptor = descriptorText.replaceAll(quoted, JSON.stringify(nextCatalog));
  const decoded = JSON.parse(nextDescriptor);
  assert.equal(catalogField(decoded, "manifest").machinesJson, nextCatalog);
  assert.equal(catalogField(decoded, "contributions").machinesJson, nextCatalog);
  const packed = packedString(oldCatalog);
  const at = pack.indexOf(packed);
  assert(at >= 0);
  assert.equal(pack.indexOf(packed, at + packed.length), -1);
  const nextPack = Buffer.concat([pack.subarray(0, at), packedString(nextCatalog), pack.subarray(at + packed.length)]);
  assert.equal(nextPack.indexOf(packedString(nextCatalog)), at);

  const string = JSON.stringify;
  const rustRecipe = 'MeasureRecipe::AnnularDrill { diameter: s("' + diameter + '"), wall_thickness: s("wallThickness"), stroke_depth: s("' + stroke + '"), required_material: StockMaterial::' + rustMaterial + ' }';
  const rustOld = 'MeasureRecipe::BoreDrill { radius: s("' + radius + '"), depth: s("' + stroke + '") }';
  const start = rust.indexOf('machine("' + machine + '"');
  const end = rust.indexOf('\n        machine("', start + 1);
  assert(start >= 0 && end > start);
  let region = replace(rust.slice(start, end), rustOld, rustRecipe);
  const oldLength = 'length("' + radius + '", (' + string(oldRadius.label.en) + ', ' + string(oldRadius.label.de) + '), ' + geometry.join(", ") + ')';
  const newLength = 'length("' + diameter + '", (' + labels.map(string).join(", ") + '), ' + doubled.join(", ") + ')';
  const newWall = 'length("wallThickness", (' + wallLabel.map(string).join(", ") + '), ' + wall.join(", ") + ')';
  region = replace(region, oldLength, newLength + ", " + newWall);
  const oldSlenderness = 'slenderness("' + stroke + '", "' + radius + '", ' + ratios[0].toFixed(1) + ', ' + ratios[1].toFixed(1) + ')';
  const oldClearance = 'edge_clearance("' + radius + '", ' + ratios[2].toFixed(1) + ', ' + ratios[3].toFixed(1) + ')';
  const rustNumber = n => Number.isInteger(n) ? n.toFixed(1) : String(n);
  region = replace(region, oldSlenderness, 'slenderness("' + stroke + '", "' + diameter + '", ' + rustNumber(ratios[0]/2) + ', ' + rustNumber(ratios[1]/2) + ')');
  region = replace(region, oldClearance, 'edge_clearance("' + diameter + '", ' + rustNumber(ratios[2]/2) + ', ' + rustNumber(ratios[3]/2) + ')');
  region = replace(region, '[vec![error("stockHeight"', '[vec![error("cutterWall", param("wallThickness"), AtMost, param("' + diameter + '"), 0.49, (' + wallMessage.map(string).join(", ") + ')), error("stockHeight"');
  const rustUpdated = replace(rust.slice(0, start) + region + rust.slice(end), "RuleSeverity, StockQuantity, WorkshopMachine", "RuleSeverity, StockMaterial, StockQuantity, WorkshopMachine");
  edited.push([sourcePath, rust, rustUpdated], [jsonPath, descriptorText, nextDescriptor], [packPath, pack, nextPack]);
}

const apply = Bun.argv.includes("--apply");
if (apply) {
  for (const [file, before] of edited) assert.deepEqual(await readFile(file, typeof before === "string" ? "utf8" : undefined), before);
  for (const [file, before, after] of edited) {
    assert.deepEqual(await readFile(file, typeof before === "string" ? "utf8" : undefined), before);
    await writeFile(file, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " annular machine catalog and descriptor changes in " + edited.length + " files");
