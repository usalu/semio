import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/";
const paths = ["🦀️.rs", "🧩️component/🔣️.json", "🧩️component/🛂️.descriptor.semio"].map(path => root + path);
const predecessor = globalThis.pocketJigPrefix ?? new Map();
const [source, text, packed] = await Promise.all(paths.map((path, i) => predecessor.get(path) ?? readFile(path, i < 2 ? "utf8" : undefined)));
const fixture = await Bun.file(new URL("./pocket-hole-jig.json", import.meta.url)).json();
const defaultTool = fixture.cases.find(row => row.id === "nominal").tool;
const descriptor = JSON.parse(text);
const topic = name => descriptor[name].topicContributions.find(row => row.payload?.machinesJson).payload;
const before = topic("manifest").machinesJson;
assert.equal(topic("contributions").machinesJson, before);
const catalogue = JSON.parse(before);
const capability = catalogue.find(row => row.id === "pocketHoleJig").capabilities.find(row => row.id === "pocketHole");
assert.equal(capability.recipe.recipe, "boreDrill");
const old = structuredClone(capability);
const names = {pocketRadius: "bitRadius", stopDepth: "boreDepth"};
const labels = {
    angle: ["Guide Angle", "Führungswinkel"],
    pilotRadius: ["Pilot Radius", "Pilotbohrerradius"],
    shoulderDepth: ["Shoulder Depth", "Absatztiefe"],
    web: ["Minimum Web", "Mindestreststärke"],
    minimumStock: ["Minimum Board Thickness", "Mindestbrettdicke"],
    guideInside: ["Guide Inner Radius", "Führungsinnenradius"],
    guideOutside: ["Guide Outer Radius", "Führungsaußenradius"],
    guideNear: ["Guide Stand-off", "Führungsabstand"],
    guideLength: ["Guide Length", "Führungslänge"],
    collarRadius: ["Collar Radius", "Anschlagringradius"],
    collarLength: ["Collar Length", "Anschlagringlänge"],
    padSpacing: ["Pad Spacing From Axis", "Druckfußabstand zur Achse"],
    padHalfWidth: ["Pad Half Width", "Halbe Druckfußbreite"],
    padHalfLength: ["Pad Half Length", "Halbe Druckfußlänge"],
    padOffset: ["Pad Offset", "Druckfußversatz"],
    padHeight: ["Pad Height", "Druckfußhöhe"],
};
const parameters = Object.entries(defaultTool).map(([field, value]) => {
    const id = names[field] ?? field;
    const existing = old.parameters.find(row => row.id === id);
    if (existing) {assert.equal(existing.value, value); return existing;}
    const [en, de] = labels[field];
    const isAngle = field === "angle";
    return {id, label: {en, de}, value, unit: isAngle ? "angle" : "length",
        min: isAngle ? 0.1 : value / 2, max: isAngle ? 0.6 : value * 2, step: isAngle ? 0.01 : value / 50};
});
capability.recipe = {recipe: "pocketJigDrill", ...Object.fromEntries(Object.keys(defaultTool).map(field => [field, names[field] ?? field]))};
capability.parameters = parameters;
capability.description = {
    en: "Drills an angled stepped pocket through the timber end with a stopped pilot, sleeve guide and two pressure pads.",
    de: "Bohrt ein schräges Stufenloch bis zur Stirnseite des Holzes mit begrenztem Pilotbohrer, Führungsbuchse und zwei Druckfüßen.",
};
const string = JSON.stringify;
const renderLabels = ({en, de}) => "(" + string(en) + ", " + string(de) + ")";
const number = value => Number.isInteger(value) ? value + ".0" : String(value);
const snake = field => field.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
function replaceUnique(text, anchor, after) {
    assert.equal(text.split(anchor).length, 2, anchor);
    return text.replace(anchor, () => after);
}
const start = source.indexOf('machine("pocketHoleJig"');
const end = source.indexOf('machine("biscuitJoiner"', start);
assert(start >= 0 && end > start);
let block = source.slice(start, end);
block = replaceUnique(block, renderLabels(old.description), renderLabels(capability.description));
const pairs = Object.entries(capability.recipe).slice(1).map(([field, id]) => snake(field) + ": s(" + string(id) + ")");
block = replaceUnique(block, 'MeasureRecipe::BoreDrill { radius: s("bitRadius"), depth: s("boreDepth") }',
    "MeasureRecipe::PocketJigDrill { " + pairs.join(", ") + " }");
const beforeParameters = block.split("\n").find(line => line.includes('vec![length("bitRadius"'));
assert(beforeParameters);
const native = parameters.map(parameter => {
    const head = [string(parameter.id), renderLabels(parameter.label), number(parameter.value)];
    const range = [parameter.min, parameter.max, parameter.step].map(number);
    if (parameter.unit === "angle") return "parameter(" + [...head, "ParameterUnit::Angle", ...range].join(", ") + ")";
    return "length(" + [...head, ...range].join(", ") + ")";
});
block = replaceUnique(block, beforeParameters, "            vec![" + native.join(", ") + "],");
const rust = source.slice(0, start) + block + source.slice(end);
const json = JSON.stringify(catalogue);
assert.equal(text.split(string(before)).length, 3);
const manifest = text.replaceAll(string(before), string(json));
function pack(text) {
    const body = Buffer.from(text);
    const length = [];
    let left = body.length;
    while (left >= 128) {
        length.push(left % 128 + 128);
        left = Math.floor(left / 128);
    }
    return Buffer.concat([Buffer.from([...length, left]), body]);
}
const needle = pack(before);
const offset = packed.indexOf(needle);
assert(offset >= 0 && packed.indexOf(needle, offset + needle.length) < 0);
const binary = Buffer.concat([packed.subarray(0, offset), pack(json), packed.subarray(offset + needle.length)]);
assert(binary.includes(pack(json)));
const format = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {stdin: Buffer.from(rust), stdout: "ignore", stderr: "pipe"});
assert.equal(format.exitCode, 0, format.stderr.toString());
assert(!Bun.argv.includes("--apply"));
export const plannedEdits = [[paths[0], source, rust], [paths[1], text, manifest], [paths[2], packed, binary]];
console.log("Staged installed pocket-hole jig and both descriptor projections.");
