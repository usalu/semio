import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions";
const byFamily = {
  plasma: { rust: "Plasma", nozzle: [0.0012, 0.0007, 0.003, 0.0001], standoff: [0.003, 0.001, 0.012, 0.0005], maximum: [0.008, 0.004, 0.012, 0.0005] },
  fiberLaser: { rust: "FiberLaser", nozzle: [0.0015, 0.0005, 0.004, 0.0001], standoff: [0.001, 0.0003, 0.004, 0.0001], maximum: [0.0025, 0.001, 0.004, 0.0001] },
  oxyFuel: { rust: "OxyFuel", nozzle: [0.0015, 0.0008, 0.004, 0.0001], standoff: [0.005, 0.002, 0.02, 0.001], maximum: [0.012, 0.005, 0.02, 0.001] },
  abrasiveWaterjet: { rust: "AbrasiveWaterjet", nozzle: [0.001, 0.0005, 0.002, 0.0001], standoff: [0.002, 0.0005, 0.006, 0.0005], maximum: [0.004, 0.002, 0.006, 0.0005] },
};
const cuts = [
  ["🔩️metal", "plasmaCutter", "plasmaCut", "plasma", "A straight edge-start pass with an ionised gas arc.", "Gerader Kantenstartschnitt mit ionisiertem Gasbogen."],
  ["🔩️metal", "fiberLaser", "laserCut", "fiberLaser", "A straight edge-start pass with a focused fiber laser.", "Gerader Kantenstartschnitt mit fokussiertem Faserlaser."],
  ["🔩️metal", "oxyFuelTorch", "flameCut", "oxyFuel", "A straight edge-start pass through mild steel with preheat and oxygen.", "Gerader Kantenstartschnitt durch Baustahl mit Vorwärmflamme und Sauerstoff."],
  ["🔩️metal", "abrasiveWaterjet", "waterjetCut", "abrasiveWaterjet", "A straight edge-start pass with a cold abrasive jet.", "Gerader Kantenstartschnitt mit kaltem Abrasivstrahl."],
  ["🤖️robotic", "waterjet", "jetCut", "abrasiveWaterjet", "A straight edge-start pass with the vertical abrasive mixing tube.", "Gerader Kantenstartschnitt mit senkrechtem abrasivem Mischrohr."],
  ["🤖️robotic", "laserCutter", "laserCut", "fiberLaser", "A straight edge-start pass with the installed vertical fiber-laser head.", "Gerader Kantenstartschnitt mit montiertem senkrechtem Faserlaserkopf."],
];
const range = (id, en, de, values) => ({ id, label: { en, de }, value: values[0], unit: "length", min: values[1], max: values[2], step: values[3] });
const removedRules = ["pierceEdge", "pierceEdgeRecommended", "edgeDistanceRecommended"];
const verticalRules = ["wristSingularity", "toolTiltRecommended", "toolTiltLimit"];
const nozzleClearance = { id: "nozzleClearance", left: { operand: "parameter", id: "standoff" }, comparison: "atMost",
  right: { operand: "parameter", id: "maxStandoff" }, factor: 1, margin: 0, severity: "error",
  message: { en: "The nozzle is above its rated working clearance.", de: "Der Düsenabstand überschreitet den zulässigen Arbeitsbereich." } };
const edits = [];
const string = JSON.stringify;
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
  const contribution = descriptor[key].topicContributions.find(entry => typeof entry.payload?.machinesJson === "string");
  assert(contribution);
  return contribution.payload;
}
function replace(source, anchor, next) {
  assert.equal(source.split(anchor).length, 2, String(anchor));
  return source.replace(anchor, next);
}

for (const extension of ["🔩️metal", "🤖️robotic"]) {
  const sourcePath = join(root, extension, "🦀️.rs");
  const component = join(root, extension, "🧩️component");
  const jsonPath = join(component, "🔣️.json");
  const packPath = join(component, "🛂️.descriptor.semio");
  const [before, beforeText, beforePack] = await Promise.all([readFile(sourcePath, "utf8"), readFile(jsonPath, "utf8"), readFile(packPath)]);
  const descriptor = JSON.parse(beforeText);
  const oldCatalog = payload(descriptor, "contributions").machinesJson;
  assert.equal(payload(descriptor, "manifest").machinesJson, oldCatalog);
  const catalog = JSON.parse(oldCatalog);
  let source = before;
  for (const [, machineId, capId, process, en, de] of cuts.filter(row => row[0] === extension)) {
    const { rust, nozzle, standoff, maximum } = byFamily[process];
    const capability = catalog.find(entry => entry.id === machineId).capabilities.find(entry => entry.id === capId);
    const recipe = { recipe: "throughProfile", process, edgeStart: true, kerf: "kerf", nozzleDiameter: "nozzleDiameter",
      standoff: "standoff", maxStandoff: "maxStandoff", maxThickness: "maxCutThickness", maxLength: "cutLength" };
    if (capability.recipe.recipe === "throughProfile") { assert.deepEqual(capability.recipe, recipe); continue; }
    assert.deepEqual(capability.recipe, { recipe: "bladeCut", kerf: "kerf", length: "cutLength", depth: "maxCutThickness" });
    const dimensions = [
      range("nozzleDiameter", "Nozzle Diameter", "Düsendurchmesser", nozzle),
      range("standoff", "Working Standoff", "Arbeitsabstand", standoff),
      range("maxStandoff", "Max Standoff", "Maximaler Arbeitsabstand", maximum),
    ];
    const description = capability.description;
    capability.recipe = recipe;
    capability.description = { en, de };
    capability.parameters = capability.parameters.filter(parameter => !["bevelAngle", "toolTilt"].includes(parameter.id));
    const kerf = capability.parameters[0];
    assert.equal(kerf.id, "kerf");
    capability.parameters.splice(1, 0, ...dimensions);
    const dropRules = capability.rules.map(rule => rule.id).filter(id => removedRules.includes(id));
    capability.rules = capability.rules.filter(rule => ![...removedRules, ...verticalRules].includes(rule.id));
    capability.rules.unshift(nozzleClearance);

    const machine = source.indexOf('machine("' + machineId + '"');
    const desc = '(' + string(description.en) + ', ' + string(description.de) + ')';
    const start = source.indexOf(desc, machine);
    const oldRecipe = 'MeasureRecipe::BladeCut { kerf: s("kerf"), length: s("cutLength"), depth: s("maxCutThickness") },';
    const oldEnd = source.indexOf(oldRecipe, start) + oldRecipe.length;
    const end = source.indexOf("\n", source.indexOf("\n", oldEnd + 1) + 1);
    assert(machine >= 0 && start > machine && oldEnd > start && end > oldEnd);
    let region = source.slice(start, end);
    const newRecipe = 'MeasureRecipe::ThroughProfile { process: ProfileProcess::' + rust + ', edge_start: true, kerf: s("kerf"), nozzle_diameter: s("nozzleDiameter"), standoff: s("standoff"), max_standoff: s("maxStandoff"), max_thickness: s("maxCutThickness"), max_length: s("cutLength") },';
    region = replace(region, desc, '(' + string(en) + ', ' + string(de) + ')');
    region = replace(region, oldRecipe, newRecipe);
    const args = ({ id, label, value, min, max, step }) => 'length(' + string(id) + ', (' + string(label.en) + ', ' + string(label.de) + '), ' + [value, min, max, step].join(", ") + ')';
    const oldKerf = args(kerf);
    region = replace(region, oldKerf, oldKerf + ", " + dimensions.map(args).join(", "));
    if (process === "plasma") {
      const bevel = region.match(/, parameter\("bevelAngle"[^\n]+?\)(?=\])/);
      assert(bevel);
      region = replace(region, bevel[0], "");
    }
    for (const rule of dropRules) {
      const obsolete = region.match(new RegExp(', (?:warning|error)\\("' + rule + '"[^\\n]*?\\)\\)'));
      assert(obsolete, rule);
      region = replace(region, obsolete[0], "");
    }
    region = replace(region, 'vec![error("stockHeight"', 'vec![error("nozzleClearance", param("standoff"), AtMost, param("maxStandoff"), 1.0, ("The nozzle is above its rated working clearance.", "Der Düsenabstand überschreitet den zulässigen Arbeitsbereich.")), error("stockHeight"');
    source = source.slice(0, start) + region + source.slice(end);
  }
  if (source !== before) {
    source = replace(source, "PlacementQuantity, RuleOperand", "PlacementQuantity, ProfileProcess, RuleOperand");
    if (extension === "🤖️robotic") {
      source = replace(source, "    let capabilities = machine.capabilities.into_iter().map(|capability| Capability { parameters: [capability.parameters, path_parameters()].concat(), rules: [capability.rules, path_rules()].concat(), ..capability }).collect();", `    let capabilities = machine.capabilities.into_iter().map(|capability| {
        let mut parameters = path_parameters();
        let mut rules = path_rules();
        if matches!(&capability.recipe, MeasureRecipe::ThroughProfile { .. }) {
            parameters.retain(|parameter| parameter.id != "toolTilt");
            rules.retain(|rule| !matches!(rule.id.as_str(), "wristSingularity" | "toolTiltRecommended" | "toolTiltLimit"));
        }
        Capability { parameters: [capability.parameters, parameters].concat(), rules: [capability.rules, rules].concat(), ..capability }
    }).collect();`);
    }
  }
  const afterCatalog = string(catalog);
  assert.equal(beforeText.split(string(oldCatalog)).length, 3);
  const afterText = beforeText.replaceAll(string(oldCatalog), string(afterCatalog));
  const decoded = JSON.parse(afterText);
  assert.equal(payload(decoded, "manifest").machinesJson, afterCatalog);
  assert.equal(payload(decoded, "contributions").machinesJson, afterCatalog);
  const oldPack = packed(oldCatalog);
  const at = beforePack.indexOf(oldPack);
  assert(at >= 0 && beforePack.indexOf(oldPack, at + oldPack.length) === -1);
  const afterPack = Buffer.concat([beforePack.subarray(0, at), packed(afterCatalog), beforePack.subarray(at + oldPack.length)]);
  assert.equal(afterPack.indexOf(packed(afterCatalog)), at);
  edits.push([sourcePath, before, source], [jsonPath, beforeText, afterText], [packPath, beforePack, afterPack]);
}

const apply = Bun.argv.includes("--apply");
if (apply) {
  for (const [file, before] of edits) assert.deepEqual(await readFile(file, typeof before === "string" ? "utf8" : undefined), before);
  for (const [file, before, after] of edits) {
    assert.deepEqual(await readFile(file, typeof before === "string" ? "utf8" : undefined), before);
    await writeFile(file, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " through-profile cutter catalogue in " + edits.length + " files");
