import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const extensions = "✏️s/🔌️plugins/🏭️process/🧩️extensions/";
const concrete = extensions + "🧱️concrete/";
const contract = await Bun.file(new URL("./diamond-wire-contract.json", import.meta.url)).json();
const neutral = await Bun.file(new URL("./diamond-wire-square-cut.json", import.meta.url)).json();
const { positiveLengthFields: lengths, housingFields, slug } = contract;
const snake = value => value.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
const q = JSON.stringify;
const path = concrete + "🦀️.rs";
const manifestPath = concrete + "🧩️component/🔣️.json";
const descriptorPath = concrete + "🧩️component/🛂️.descriptor.semio";
const [source, manifest, descriptor] = await Promise.all([
    readFile(path, "utf8"), readFile(manifestPath, "utf8"), readFile(descriptorPath),
]);
const component = JSON.parse(manifest);
const payload = key => component[key].topicContributions.find(contribution => contribution.payload?.machinesJson).payload;
const previous = payload("contributions").machinesJson;
assert.equal(payload("manifest").machinesJson, previous);
const catalogue = JSON.parse(previous);
const capability = catalogue.find(machine => machine.id === "wireSaw").capabilities.find(capability => capability.id === "wireCut");
const old = structuredClone(capability);
assert.equal(old.recipe.recipe, "bladeCut");

const settings = [
    ["guideOffset", "Guide Offset", "Führungsabstand", 0.11, 0.06, 0.3, 0.005],
    ["returnOffset", "Return Offset", "Rücklaufabstand", 0.2, 0.12, 0.6, 0.01],
    ["approachClearance", "Approach Clearance", "Anfahrfreiraum", 0.02, 0.01, 0.08, 0.001],
    ["exitClearance", "Exit Clearance", "Auslauffreiraum", 0.02, 0.01, 0.08, 0.001],
    ["guidePitchRadius", "Guide Pitch Radius", "Führungs-Teilkreisradius", 0.05, 0.03, 0.15, 0.002],
    ["drivePitchRadius", "Drive Pitch Radius", "Antriebs-Teilkreisradius", 0.08, 0.04, 0.2, 0.002],
    ["guideWidth", "Guide Width", "Führungsbreite", 0.04, 0.02, 0.08, 0.001],
    ["driveWidth", "Drive Width", "Antriebsbreite", 0.06, 0.025, 0.12, 0.001],
    ["sideClearance", "Guide Side Clearance", "Seitlicher Führungsfreiraum", 0.05, 0.015, 0.12, 0.005],
    ["railHalfWidth", "Rail Half Width", "Halbe Schienenbreite", 0.025, 0.01, 0.08, 0.002],
    ["driveHousingX", "Drive Housing X", "Antriebsgehäuse X", neutral.rig.driveHousing[0], 0.04, 0.3, 0.005],
    ["driveHousingY", "Drive Housing Y", "Antriebsgehäuse Y", neutral.rig.driveHousing[1], 0.04, 0.3, 0.005],
    ["driveHousingZ", "Drive Housing Z", "Antriebsgehäuse Z", neutral.rig.driveHousing[2], 0.04, 0.3, 0.005],
];
const parameter = ([id, en, de, value, min, max, step]) => ({ id, label: { en, de }, value, unit: "length", min, max, step });
const additions = settings.map(parameter);
capability.description = {
    en: "Crosscuts cured concrete with a descending four-sheave diamond wire loop.",
    de: "Trennt ausgehärteten Beton mit einer absenkbaren Diamantseilschlaufe und vier Seilrollen.",
};
capability.recipe = {
    recipe: slug,
    ...Object.fromEntries(lengths.map(field => [field, field])),
    driveHousing: housingFields,
};
capability.parameters = [
    { ...old.parameters[0], id: "wireDiameter", label: { en: "Wire Diameter", de: "Seildurchmesser" } },
    ...old.parameters.slice(1), ...additions,
];
const loop = capability.rules.find(rule => rule.id === "wireLoop");
assert.equal(loop.left.quantity, "width");
loop.left.quantity = "depth";
for (const id of [...lengths, ...housingFields]) {
    const matches = capability.parameters.filter(parameter => parameter.id === id);
    assert.equal(matches.length, 1, id);
    const [value] = matches;
    assert(value.min <= value.value && value.value <= value.max && value.step > 0, id);
}

const start = source.indexOf('machine("wireSaw"');
const end = source.indexOf('machine("diamondChainSaw"', start);
assert(start >= 0 && end > start);
const block = source.slice(start, end);
const replace = (before, anchor, after) => {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
};
const keys = lengths.map(field => snake(field) + ": s(" + q(field) + ")");
const recipe = "MeasureRecipe::DiamondWireCrosscut { " + keys.join(", ") + ", drive_housing: ["
    + housingFields.map(field => "s(" + q(field) + ")").join(", ") + "] }";
const render = value => "length(" + q(value.id) + ", (" + q(value.label.en) + ", " + q(value.label.de) + "), "
    + [value.value, value.min, value.max, value.step].join(", ") + ")";
const description = value => "(" + q(value.en) + ", " + q(value.de) + ")";
let after = replace(block, description(old.description), description(capability.description));
after = replace(after, 'MeasureRecipe::BladeCut { kerf: s("kerf"), length: s("wireSpan"), depth: s("maxSection") }', recipe);
after = replace(after, 'length("kerf", ("Kerf", "Schnittfuge"), 0.011, 0.008, 0.015, 0.001)', render(capability.parameters[0]));
after = replace(after, 'length("maxSection", ("Max Section", "Maximaler Querschnitt"), 2.5, 0.5, 6.0, 0.5)',
    'length("maxSection", ("Max Section", "Maximaler Querschnitt"), 2.5, 0.5, 6.0, 0.5), ' + additions.map(render).join(", "));
after = replace(after, 'error("wireLoop", stock(Width)', 'error("wireLoop", stock(Depth)');

function prefixed(value) {
    const body = Buffer.from(value);
    const prefix = [];
    let length = body.length;
    while (length >= 128) {
        prefix.push((length % 128) + 128);
        length = Math.floor(length / 128);
    }
    return Buffer.concat([Buffer.from([...prefix, length]), body]);
}
const json = JSON.stringify(catalogue);
assert.equal(manifest.split(q(previous)).length, 3);
const nextManifest = manifest.replaceAll(q(previous), q(json));
const needle = prefixed(previous);
const index = descriptor.indexOf(needle);
assert(index >= 0 && descriptor.indexOf(needle, index + needle.length) < 0);
const nextDescriptor = Buffer.concat([descriptor.subarray(0, index), prefixed(json), descriptor.subarray(index + needle.length)]);

const plannedEdits = [
    [path, source, source.slice(0, start) + after + source.slice(end)],
    [manifestPath, manifest, nextManifest],
    [descriptorPath, descriptor, nextDescriptor],
];
for (const extension of ["🪵️wood", "🧱️concrete", "🔩️metal", "🤖️robotic"]) {
    const test = extensions + extension + "/🧪️tests/🔬️unit/🦀️.rs";
    const text = await Bun.file(test).text();
    const line = text.split("\n").find(line => line.trimStart().startsWith("MeasureRecipe::ChainBarCrosscut {"));
    const names = lengths.map(snake);
    const arm = "            MeasureRecipe::DiamondWireCrosscut { " + names.join(", ")
        + ", drive_housing } => vec![" + [...names, "&drive_housing[0]", "&drive_housing[1]", "&drive_housing[2]"].join(", ") + "],";
    plannedEdits.push([test, text, replace(text, line, line + "\n" + arm)]);
}
assert(nextDescriptor.includes(prefixed(json)));
assert(!Bun.argv.includes("--apply"));
console.log("Verified installed diamond-wire catalogue, packed descriptor and recipe exhaustiveness");
export { plannedEdits };

