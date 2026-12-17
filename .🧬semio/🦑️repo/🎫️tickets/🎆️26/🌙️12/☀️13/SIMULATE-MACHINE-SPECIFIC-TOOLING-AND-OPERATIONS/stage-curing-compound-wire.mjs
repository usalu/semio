import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = await Bun.file(import.meta.dir + "/curing-compound-spray.json").json();
const slug = "curingCompoundSpray";
const name = "CuringCompoundSpray";
const wireName = "curing_compound_spray";
const tool = Object.keys(fixture.setup);
const fields = [...tool, "datum", "surfaceReady"];
const triples = new Set(["chassisSize", "datum"]);
const kindOf = (field, recipe) => recipe ? "binding" : field === "surfaceReady" ? "bool" : "number";
const definitions = [
    {union: "Process3dMeasure", key: "measure", tag: 42, fields, sample: {measure: slug, ...fixture.setup, datum: fixture.start, surfaceReady: true}},
    {union: "Process3dMeasureRecipe", key: "recipe", tag: 45, fields: tool,
        sample: {recipe: slug, ...Object.fromEntries(tool.map(field => [field, triples.has(field) ? ["chassisX", "chassisY", "chassisZ"] : field]))}},
];
const edits = [];
const read = file => globalThis.curingCompoundPrefix?.get(file) ?? readDisk(file, "utf8");
const once = (source, anchor, next) => {
    assert(anchor);
    assert.equal(source.split(anchor).length, 2, anchor);
    return source.replace(anchor, () => next);
};
const snake = field => field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase());

for (const [file, projections] of [
    ["🔣️.json", [["$defs", "Process3dMeasure", "oneOf"], ["$defs", "Process3dMeasureRecipe", "oneOf"]]],
    ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", [["properties", "step", "properties", "measure", "oneOf"]]],
    ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", [["properties", "newMeasure", "oneOf"]]],
]) {
    const path = root + file;
    const before = await read(path);
    let result = before;
    for (const at of projections) {
        const recipe = at.includes("Process3dMeasureRecipe");
        const projection = definitions[Number(recipe)];
        const scalar = field => {
            if (recipe) return {type: "string", minLength: 1};
            if (field === "surfaceReady") return {type: "boolean"};
            if (field === "datum") return {type: "number"};
            if (field === "delay") return {type: "number", minimum: 0};
            return {type: "number", exclusiveMinimum: 0};
        };
        const properties = {[projection.key]: {const: slug}};
        for (const field of projection.fields) {
            properties[field] = triples.has(field) ?
                {type: "array", items: scalar(field), minItems: 3, maxItems: 3} : scalar(field);
        }
        const leaf = {type: "object", properties, required: Object.keys(properties), additionalProperties: false};
        result = applyEdits(result, modify(result, [...at, -1], leaf, {
            isArrayInsertion: true, formattingOptions: {insertSpaces: true, tabSize: 2},
        }));
        const parsed = JSON.parse(result);
        const accepts = new Ajv({strict: false, strictNumbers: true}).compile({oneOf: at.reduce((owner, part) => owner[part], parsed), $defs: parsed.$defs});
        assert(accepts(projection.sample), JSON.stringify(accepts.errors));
        if (!recipe) {
            const sample = projection.sample;
            assert(accepts({...sample, surfaceReady: false, delay: 0}));
            for (const bad of [{flow: 0}, {delay: -1}, {surfaceReady: 1}, {datum: [0, 0]}, {pose: {}}]) {
                assert(!accepts({...sample, ...bad}));
            }
        }
    }
    edits.push([path, before, result]);
}

for (const parent of ["", "📸️snapshot/"]) {
    const graphPath = root + parent + "🔗️.graphql";
    const protoPath = root + parent + "🛰️.proto";
    const graph = await read(graphPath);
    const proto = await read(protoPath);
    let graphql = graph;
    let protobufText = proto;
    for (const projection of definitions) {
        const recipe = projection.key === "recipe";
        const type = projection.union + name;
        const graphTypes = {binding: "String", number: "Binary64Word", bool: "Boolean"};
        const protoTypes = {binding: "string", number: "double", bool: "bool"};
        const line = graphql.split("\n").find(value => value.startsWith("union " + projection.union + " = "));
        const args = projection.fields.map(field => {
            const scalar = graphTypes[kindOf(field, recipe)];
            return field + ": " + (triples.has(field) ? "[" + scalar + "!]!" : scalar + "!");
        });
        graphql = once(graphql, line, line + " | " + type) + "\ntype " + type + " { " +
            [projection.key + ": String!", ...args].join(" ") + " }\n";
        const parsed = protobuf.parse(protobufText);
        const union = parsed.root.lookupType(parsed.package + "." + projection.union);
        assert(!union.fieldsArray.some(field => field.id === projection.tag));
        const latest = union.fieldsArray.reduce((highest, field) => field.id > highest.id ? field : highest);
        const anchor = protobufText.split("\n").find(value => value.includes(" " + snake(latest.name) + " = " + latest.id + ";"));
        const argsProto = projection.fields.map((field, index) =>
            (triples.has(field) ? "repeated " : "") + protoTypes[kindOf(field, recipe)] + " " + snake(field) + " = " + (index + 1) + ";"
        );
        protobufText = once(protobufText, anchor, anchor + "\n    " + type + " " + wireName + " = " + projection.tag + ";") +
            "\nmessage " + type + " { " + argsProto.join(" ") + " }\n";
        assert(parseGraphQL(graphql).definitions.some(value => value.name?.value === type));
        const updated = protobuf.parse(protobufText);
        const wrapper = updated.root.lookupType(updated.package + "." + projection.union);
        const input = {[slug]: Object.fromEntries(projection.fields.map(field => [field, projection.sample[field]]))};
        assert.equal(wrapper.fields[slug].id, projection.tag);
        assert.deepEqual(wrapper.toObject(wrapper.decode(wrapper.encode(wrapper.fromObject(input)).finish()),{defaults:true}), input);
    }
    edits.push([graphPath, graph, graphql], [protoPath, proto, protobufText]);
}

const path = root + "📸️snapshot/🟦️.ts";
const before = await read(path);
let typescript = before;
for (const projection of definitions) {
    const recipe = projection.key === "recipe";
    const disc = projection.key + ': "' + slug + '"';
    const types = {binding: "string", number: "Binary64", bool: "boolean"};
    const line = typescript.split("\n").find(value => value.startsWith("export type " + projection.union + "="));
    const args = projection.fields.map(field => {
        const scalar = types[kindOf(field, recipe)];
        return field + ": " + (triples.has(field) ? "[" + [scalar, scalar, scalar].join(", ") + "]" : scalar);
    });
    typescript = once(typescript, line, line.slice(0, -1) + " | {" + [disc, ...args].join("; ") + "};");
    if (recipe) {
        const anchor = 'default:throw Error("Process3d unknown recipe")';
        const values = tool.map(field => field + ": " + (triples.has(field) ? "tripleText" : "processText") + "(r." + field + ")");
        typescript = once(typescript, anchor, 'case "' + slug + '": return {' + [disc, ...values].join(", ") + "};" + anchor);
        continue;
    }
    const anchor = 'const pose=parseProcess3dPose(r.pose);switch(r.measure)';
    const parsedTools = tool.map(field => field + ": " + (triples.has(field) ? "triple" : "parseBinary64") + "(r." + field + ")");
    const branch = 'if (r.measure === "' + slug + '") { const settings = {' + parsedTools.join(", ") + '}; ' +
        'const datum = triple(r.datum); if (Object.hasOwn(r,"pose") || typeof r.surfaceReady !== "boolean" || ' +
        '!Object.entries(settings).every(([field, value]) => (Array.isArray(value) ? value : [value]).map(binary64Value)' +
        '.every(number => Number.isFinite(number) && (field === "delay" ? number >= 0 : number > 0))) || ' +
        '!datum.map(binary64Value).every(Number.isFinite)) throw Error("Invalid curing compound spray"); ' +
        "return {" + disc + ", ...settings, datum, surfaceReady: r.surfaceReady}; } ";
    typescript = once(typescript, anchor, branch + anchor);
}
const url = import.meta.resolve("@semio-tech/framework/value/ieee754");
const js = new Bun.Transpiler({loader: "ts"}).transformSync(typescript.replaceAll("@semio-tech/framework/value/ieee754", url));
const projection = await import("data:text/javascript;base64," + Buffer.from(js).toString("base64"));
const native = {measure: slug, ...Object.fromEntries(fields.map(field => {
    const value = definitions[0].sample[field];
    return [field, field === "surfaceReady" ? value : triples.has(field) ? value.map(binary64) : binary64(value)];
}))};
assert.deepEqual(projection.parseProcess3dMeasure(native), native);
assert.deepEqual(projection.parseProcess3dMeasureRecipe(definitions[1].sample), definitions[1].sample);
assert.deepEqual(projection.parseProcess3dMeasure({...native, surfaceReady: false}), {...native, surfaceReady: false});
for (const bad of [{surfaceReady: 1}, {flow: binary64(0)}, {datum: [binary64(0)]}, {pose: {}}]) {
    assert.throws(() => projection.parseProcess3dMeasure({...native, ...bad}));
}
edits.push([path, before, typescript]);
export const plannedEdits = edits;
console.log("Curing compound wire verified in " + edits.length + " projections, with reserved measure 42 and recipe 45.");
