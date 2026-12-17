import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";

const folder = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/";
const paths = ["🦀️.rs", "🧩️component/🔣️.json", "🧩️component/🛂️.descriptor.semio"].map(path => folder + path);
const [source, text, packed] = await Promise.all(paths.map((path,index) => globalThis.curingCompoundPrefix?.get(path) ??
    readDisk(path,index === 2 ? undefined : "utf8")));
const fixture = await Bun.file(import.meta.dir + "/curing-compound-spray.json").json();
const doc = JSON.parse(text);
const payload = key => doc[key].topicContributions.find(entry => entry.payload?.machinesJson).payload;
const before = payload("contributions").machinesJson;
assert.equal(before,payload("manifest").machinesJson);
const catalogue = JSON.parse(before);
const cap = catalogue.find(machine => machine.id === "curingSystem").capabilities.find(tool => tool.id === "curingCompound");
assert.equal(cap.recipe.recipe,"boxAttach");

const values = fixture.setup;
const fields = Object.keys(values);
const ids = {width:"sprayWidth", length:"sprayDepth", film:"filmThickness", delay:"applyDelay"};
const axes = ["X", "Y", "Z"];
const id = field => ids[field] ?? field;
const unit = {delay:"duration", fan:"angle", flow:"volumeFlow", speed:"speed", efficiency:"ratio"};
const entries = {
    standoff: ["Nozzle standoff", "Düsenabstand", 0.2, 1, 0.05],
    fan: ["Spray fan angle", "Spritzfächerwinkel", Math.PI / 6, Math.PI * 2 / 3, Math.PI / 36],
    flow: ["Pump delivery", "Förderstrom", 0.00001, 0.0002, 0.000005],
    speed: ["Traverse speed", "Vorschubgeschwindigkeit", 0.05, 0.6, 0.01],
    efficiency: ["Transfer efficiency", "Übertragungswirkungsgrad", 0.3, 1, 0.05],
    nozzleRadius: ["Nozzle radius", "Düsenradius", 0.01, 0.1, 0.005],
    chassisSize: ["Sprayer head", "Sprühkopf", 0.05, 0.3, 0.01],
    traverse: ["Maximum travel", "Maximaler Verfahrweg", 0.2, 4, 0.1],
};
const original = new Map(cap.parameters.map(parameter => [parameter.id,parameter]));
const parameters = fields.flatMap(field => {
    const known = original.get(id(field));
    if (known) {
        assert.equal(known.value,values[field]);
        return [known];
    }
    const [en,de,min,max,step] = entries[field];
    const value = values[field];
    const vector = Array.isArray(value);
    return (vector ? value : [value]).map((part, axis) => ({
        id: id(field) + (vector ? axes[axis] : ""), label: {en: en + (vector ? " " + axes[axis] : ""), de: de + (vector ? " " + axes[axis] : "")},
        value: part, unit: unit[field] ?? "length", min, max, step,
    }));
});
for (const {id, value, min, max, step} of parameters) {
    const count = (value - min) / step;
    assert(value >= min && value <= max && Math.abs(count - Math.round(count)) < 1e-6,id);
}
const recipe = {
    recipe: "curingCompoundSpray",
    ...Object.fromEntries(fields.map(field => [field, Array.isArray(values[field]) ? axes.map(axis => id(field) + axis) : id(field)])),
};
cap.recipe = recipe;
cap.parameters = parameters;
const oldDescription = cap.description;
cap.description = {
    en: "Applies a metered membrane with a nozzle fan after bleeding ends and before the fresh surface dries.",
    de: "Trägt nach dem Bluten und vor dem Austrocknen mit einem Düsenfächer einen dosierten Film auf.",
};

const start = source.indexOf('            capability("curingCompound"');
const end = source.indexOf('        machine("demouldingRig"',start);
assert(start >= 0 && end > start);
let block = source.slice(start,end);
function once(s, anchor, next) {
    assert.equal(s.split(anchor).length,2,anchor);
    return s.replace(anchor, () => next);
}
block = once(block,'MeasureRecipe::BoxAttach { width: s("sprayWidth"), depth: s("sprayDepth"), height: s("filmThickness") }',
    "MeasureRecipe::CuringCompoundSpray { " + fields.map(field => {
        const part = recipe[field];
        const snake = field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase());
        const arg = value => "s(" + JSON.stringify(value) + ")";
        return snake + ": " + (Array.isArray(part) ? "[" + part.map(arg).join(", ") + "]" : arg(part));
    }).join(", ") + " }");
block = once(block, JSON.stringify(oldDescription.en), JSON.stringify(cap.description.en));
block = once(block, JSON.stringify(oldDescription.de), JSON.stringify(cap.description.de));
const paramsStart = block.indexOf('                vec![length("sprayWidth"');
const paramsEnd = block.indexOf('\n                vec![error("bleedWater"',paramsStart);
assert(paramsStart >= 0 && paramsEnd > paramsStart);
const numeric = value => String(value) + (Number.isInteger(value) ? ".0" : "");
const rustUnit = {angle:"Angle", duration:"Duration", volumeFlow:"VolumeFlow", speed:"Speed", ratio:"Ratio"};
const declarations = parameters.map(parameter => {
    const prefix = JSON.stringify(parameter.id) + ", (" + JSON.stringify(parameter.label.en) + ", " + JSON.stringify(parameter.label.de) + "), ";
    const scalars = [parameter.value,parameter.min,parameter.max,parameter.step].map(numeric);
    if (parameter.unit === "length") return "length(" + prefix + scalars.join(", ") + ")";
    return "parameter(" + prefix + [scalars[0], "ParameterUnit::" + rustUnit[parameter.unit], ...scalars.slice(1)].join(", ") + ")";
});
block = block.slice(0,paramsStart) + "                vec![" + declarations.join(", ") + "]," + block.slice(paramsEnd);
const after = source.slice(0,start) + block + source.slice(end);
const next = JSON.stringify(catalogue);
assert.equal(text.split(JSON.stringify(before)).length,3);
const descriptor = text.replaceAll(JSON.stringify(before),JSON.stringify(next));
function pack(value) {
    const bytes = Buffer.from(value);
    const prefix = [];
    let left = bytes.length;
    while (left >= 128) {
        prefix.push(left % 128 + 128);
        left = Math.floor(left / 128);
    }
    return Buffer.concat([Buffer.from([...prefix,left]),bytes]);
}
const existing = pack(before);
const index = packed.indexOf(existing);
assert(index >= 0 && packed.indexOf(existing,index+existing.length) < 0);
const bytes = Buffer.concat([packed.subarray(0,index),pack(next),packed.subarray(index+existing.length)]);
const fmt = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {
    stdin: Buffer.from(after), stdout: "ignore", stderr: "pipe",
});
assert.equal(fmt.exitCode,0,fmt.stderr.toString());
export const plannedEdits = [[paths[0],source,after],[paths[1],text,descriptor],[paths[2],packed,bytes]];
console.log("Curing Compound dry-checked across authored Rust and both catalogue publications.");
