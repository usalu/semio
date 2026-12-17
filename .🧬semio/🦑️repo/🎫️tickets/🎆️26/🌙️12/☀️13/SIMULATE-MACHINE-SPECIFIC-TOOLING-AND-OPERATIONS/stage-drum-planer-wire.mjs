import assert from "node:assert/strict";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const readSource = path => globalThis.drumPlanerMiterPrefix?.get(path) ?? Bun.file(path).text();
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const contract = await Bun.file(new URL("./drum-planer-contract.json", import.meta.url)).json();
const fixture = await Bun.file(new URL("./drum-planer-pass.json", import.meta.url)).json();
const variants = contract.variants.map(descriptor => {
    const input = fixture.cases.find(row => row.id === descriptor.fixtureId);
    const measure = { measure: descriptor.slug, ...input.tool, feed: input.feed };
    const recipe = { recipe: descriptor.slug };
    for (const [field, value] of Object.entries(input.tool)) {
        if (!descriptor.authored.includes(field)) recipe[field] = Array.isArray(value) ? descriptor.vectorSettings[field] : field;
    }
    return { ...descriptor, input, measure, recipe };
});
const snake = value => value.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
const plans = [];
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
function payload(variant, isRecipe) {
    const key = isRecipe ? "recipe" : "measure";
    const example = variant[key];
    return { key, example, entries: Object.entries(example).filter(([field]) => field !== key) };
}

const projections = [
    ["🔣️.json", [["$defs", "Process3dMeasure", "oneOf"], ["$defs", "Process3dMeasureRecipe", "oneOf"]]],
    ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", [["properties", "step", "properties", "measure", "oneOf"]]],
    ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", [["properties", "newMeasure", "oneOf"]]],
];
for (const [file, entries] of projections) {
    const path = root + file;
    const before = await readSource(path);
    let after = before;
    for (const at of entries) {
        const isRecipe = at.includes("Process3dMeasureRecipe");
        const list = document => at.reduce((value, property) => value[property], document);
        for (const variant of variants) {
            const selected = payload(variant, isRecipe);
            const properties = { [selected.key]: { const: variant.slug } };
            for (const [field, value] of selected.entries) {
                const signed = [...variant.authored, ...variant.signed, "feed"].includes(field);
                const element = isRecipe ? { type: "string", minLength: 1 }
                    : signed ? { type: "number" } : { type: "number", exclusiveMinimum: 0 };
                properties[field] = Array.isArray(value) ? { type: "array", items: element, minItems: value.length, maxItems: value.length } : element;
            }
            assert(!list(JSON.parse(after)).some(value => value.properties[selected.key].const === variant.slug));
            after = applyEdits(after, modify(after, [...at, -1], {
                type: "object", properties, required: Object.keys(properties), additionalProperties: false,
            }, { isArrayInsertion: true, formattingOptions: { insertSpaces: true, tabSize: 2 } }));
            const document = JSON.parse(after);
            const accepts = new Ajv({ strict: false, strictNumbers: true }).compile({ oneOf: list(document), $defs: document.$defs });
            assert(accepts(selected.example), JSON.stringify(accepts.errors));
            if (!isRecipe) {
                assert(!accepts({ ...selected.example, pose: {} }));
                assert(!accepts({ ...selected.example, radius: 0 }));
                assert(!accepts({ ...selected.example, feed: [1] }));
            }
        }
    }
    plans.push([path, before, after]);
}

for (const scope of ["", "📸️snapshot/"]) {
    const graphPath = root + scope + "🔗️.graphql";
    const protoPath = root + scope + "🛰️.proto";
    const graph = await readSource(graphPath);
    const proto = await readSource(protoPath);
    let graphAfter = graph;
    let protoAfter = proto;
    for (const variant of variants) {
        for (const [kind, isRecipe] of [["Measure", false], ["MeasureRecipe", true]]) {
            const selected = payload(variant, isRecipe);
            const union = "Process3d" + kind;
            const name = union + variant.kind;
            const tag = isRecipe ? variant.recipeTag : variant.measureTag;
            const graphType = isRecipe ? "String" : "Binary64Word";
            const protoType = isRecipe ? "string" : "double";
            const graphFields = selected.entries.map(([field, value]) => field + ": " + (Array.isArray(value) ? "[" + graphType + "!]!" : graphType + "!"));
            const protoFields = selected.entries.map(([field, value], index) =>
                (Array.isArray(value) ? "repeated " : "") + protoType + " " + snake(field) + " = " + (index + 1) + ";");

            const graphAnchor = graphAfter.split("\n").find(line => line.startsWith("union " + union + " = "));
            graphAfter = patch(graphAfter, graphAnchor, graphAnchor + " | " + name)
                + "\ntype " + name + " { " + selected.key + ": String! " + graphFields.join(" ") + " }\n";
            const old = protobuf.parse(protoAfter);
            const target = old.root.lookupType(old.package + "." + union);
            const last = target.fieldsArray.reduce((result, field) => field.id > result.id ? field : result);
            const protoAnchor = protoAfter.split("\n").find(line => line.includes(" " + snake(last.name) + " = " + last.id + ";"));
            protoAfter = patch(protoAfter, protoAnchor, protoAnchor + "\n    " + name + " " + snake(variant.slug) + " = " + tag + ";")
                + "\nmessage " + name + " { " + protoFields.join(" ") + " }\n";
            const parsed = protobuf.parse(protoAfter);
            const type = parsed.root.lookupType(parsed.package + "." + union);
            const encoded = { [variant.slug]: Object.fromEntries(selected.entries) };
            assert.equal(type.fields[variant.slug].id, tag);
            assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(encoded)).finish()), { defaults: true }), encoded);
            assert(parseGraphQL(graphAfter).definitions.some(definition => definition.name?.value === name));
        }
    }
    plans.push([graphPath, graph, graphAfter], [protoPath, proto, protoAfter]);
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await readSource(tsPath);
let tsAfter = ts;
for (const variant of variants) {
    for (const [name, isRecipe] of [["Process3dMeasure", false], ["Process3dMeasureRecipe", true]]) {
        const selected = payload(variant, isRecipe);
        const discriminator = selected.key + ':"' + variant.slug + '"';
        const line = tsAfter.split("\n").find(line => line.startsWith("export type " + name + "="));
        const scalar = isRecipe ? "string" : "Binary64";
        const fields = selected.entries.map(([field, value]) => field + ":" + (Array.isArray(value) ? "[" + value.map(() => scalar).join(",") + "]" : scalar));
        tsAfter = patch(tsAfter, line, line.slice(0, -1) + "|{" + discriminator + ";" + fields.join(";") + "};");
        const anchor = isRecipe ? 'default:throw Error("Process3d unknown recipe")' : 'const pose=parseProcess3dPose(r.pose);switch(r.measure)';
        const parse = isRecipe ? "processText" : "parseBinary64";
        const values = selected.entries.map(([field, sample]) => {
            if (!Array.isArray(sample)) return "const " + field + "=" + parse + "(r." + field + ");";
            const raw = field + "Array";
            return "const " + raw + "=processArray(r." + field + ");if(" + raw + '.length!==2)throw Error("Invalid planer pair");'
                + "const " + field + ":[" + scalar + "," + scalar + "]=[" + parse + "(" + raw + "[0])," + parse + "(" + raw + "[1])];";
        }).join("");
        const terms = selected.entries.map(([field, sample]) => Array.isArray(sample) ? "..." + field : field);
        const positive = selected.entries.filter(([field]) => ![...variant.authored, ...variant.signed, "feed"].includes(field))
            .map(([field, sample]) => Array.isArray(sample) ? "..." + field : field);
        const start = isRecipe ? 'case"' + variant.slug + '":{' : 'if(r.measure==="' + variant.slug + '"){';
        const checks = isRecipe ? "" : 'if(Object.hasOwn(r,"pose")||![' + terms.join(",") + '].map(binary64Value).every(Number.isFinite)||!['
            + positive.join(",") + '].map(binary64Value).every(v=>v>0)||binary64Value(feed[1])<=binary64Value(feed[0]))throw Error("Invalid planer pass");'
            + (variant.signed.includes("rollerOffsets") ? 'if(binary64Value(rollerOffsets[0])>=0||binary64Value(rollerOffsets[1])<=0)throw Error("Invalid feed roller offsets");' : "");
        tsAfter = patch(tsAfter, anchor, start + values + checks + "return{" + discriminator + "," + selected.entries.map(([field]) => field).join(",") + "};}" + anchor);
    }
}
const scalarPath = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalarPath));
const projection = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
for (const variant of variants) {
    const { entries } = payload(variant, false);
    const native = { measure: variant.slug, ...Object.fromEntries(entries.map(([field, value]) =>
        [field, Array.isArray(value) ? value.map(binary64) : binary64(value)])) };
    assert.deepEqual(projection.parseProcess3dMeasure(native), native);
    assert.deepEqual(projection.parseProcess3dMeasureRecipe(variant.recipe), variant.recipe);
    assert.throws(() => projection.parseProcess3dMeasure({ ...native, radius: binary64(0) }));
    assert.throws(() => projection.parseProcess3dMeasure({ ...native, pose: {} }));
}
plans.push([tsPath, ts, tsAfter]);
assert(!Bun.argv.includes("--apply"));
console.log("Verified thicknesser and jointer wire projections across " + plans.length + " paths");
export { plans as plannedEdits };

