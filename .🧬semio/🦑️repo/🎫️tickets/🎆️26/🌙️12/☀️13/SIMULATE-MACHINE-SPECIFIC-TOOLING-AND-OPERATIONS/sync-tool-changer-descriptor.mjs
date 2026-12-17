import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/";
const source = await readFile(root + "🦀️.rs", "utf8");
const manifestPath = root + "🧩️component/🔣️.json";
const packPath = root + "🧩️component/🛂️.descriptor.semio";
const [before, pack] = await Promise.all([readFile(manifestPath, "utf8"), readFile(packPath)]);
const manifest = JSON.parse(before);
const payload = key => manifest[key].topicContributions.find(row => row.payload?.machinesJson).payload;
const previous = payload("contributions").machinesJson;
assert.equal(payload("manifest").machinesJson, previous);
const catalog = JSON.parse(previous);
const tool = catalog.find(machine => machine.id === "toolChanger").capabilities.find(capability => capability.id === "toolChange");
assert.equal(tool.recipe.recipe, "sphereCut");
const machine = source.slice(source.indexOf('machine("toolChanger"'), source.indexOf('machine("palletisingRobot"'));
const bindings = [...machine.matchAll(/([a-z_]+): s\("([^"]+)"\)/g)];
assert.equal(bindings.length, 5);
const camel = key => key.replace(/_([a-z])/g, (_, ch) => ch.toUpperCase());
tool.recipe = { recipe: "toolChange", ...Object.fromEntries(bindings.map(([, field, id]) => [camel(field), id])) };
const newParameter = (id, unit) => {
  const match = machine.split("\n").find(line => line.includes('"' + id + '"') && line.includes("vec!["));
  const text = match.match(new RegExp('"' + id + '", \\("([^"]+)", "([^"]+)"\\), ([0-9.]+), (?:ParameterUnit::Count, )?([0-9.]+), ([0-9.]+), ([0-9.]+)'));
  assert(text, id);
  const [, en, de, value, min, max, step] = text;
  return { id, label: { en, de }, value: Number(value), unit, min: Number(min), max: Number(max), step: Number(step) };
};
tool.parameters = [newParameter("toolIndex", "count"), ...tool.parameters.flatMap(p =>
  p.id === "toolRadius" ? [newParameter("flangeOffset", "length")] : [p])];
const obsolete = new Set(["probeThickness", "toolEnvelope", "toolEnvelopeRecommended", "dockClearance"]);
tool.rules = tool.rules.filter(rule => !obsolete.has(rule.id));
const probe = {
  id: "probeClearance", left: { operand: "placement", quantity: "edgeDistance" },
  comparison: "atLeast", right: { operand: "parameter", id: "probeRadius" }, factor: 1, margin: 0, severity: "error",
  message: { en: "The probe ball overhangs the workpiece face.", de: "Die Tastkugel ragt über die Werkstückfläche hinaus." },
};
assert(machine.includes(probe.message.en) && machine.includes(probe.message.de));
tool.rules.splice(tool.rules.findIndex(rule => rule.id === "changeTimeRecommended") + 1, 0, probe);
tool.duration = { setupSeconds: 0, secondsPerCubicMeter: 0 };
assert(machine.includes("(0.0, 0.0)"));
const projected = JSON.stringify(catalog);
assert.equal(before.split(JSON.stringify(previous)).length, 3);
const after = before.replaceAll(JSON.stringify(previous), JSON.stringify(projected));
const packed = text => {
  const bytes = Buffer.from(text);
  let length = bytes.length;
  const header = [];
  while (length >= 128) {
    header.push(length % 128 + 128);
    length = Math.floor(length / 128);
  }
  return Buffer.concat([Buffer.from([...header, length]), bytes]);
};
const oldBytes = packed(previous);
const offset = pack.indexOf(oldBytes);
assert(offset >= 0 && pack.indexOf(oldBytes, offset + oldBytes.length) === -1);
const newPack = Buffer.concat([pack.subarray(0, offset), packed(projected), pack.subarray(offset + oldBytes.length)]);
assert.equal(newPack.indexOf(packed(projected)), offset);
if (Bun.argv.includes("--apply")) {
  assert.equal(await readFile(manifestPath, "utf8"), before);
  assert.deepEqual(await readFile(packPath), pack);
  assert.equal(await readFile(root + "🦀️.rs", "utf8"), source);
  await writeFile(manifestPath, after);
  await writeFile(packPath, newPack);
}
console.log("Tool changer source, manifest and packed operation agree");
