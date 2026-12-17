import assert from "node:assert/strict";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const contract = await Bun.file(new URL("./diamond-wire-contract.json", import.meta.url)).json();
const { slug, positiveLengthFields: lengths, housingFields, measureProtoTag, recipeProtoTag } = contract;
const rustName = "DiamondWireCrosscut";
const snake = name => name.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
const measure = { measure: slug, ...contract.example };
const recipe = {
    recipe: slug,
    ...Object.fromEntries(lengths.map(name => [name, name])),
    driveHousing: housingFields,
};
const lists = [
    ["🔣️.json", [["$defs", "Process3dMeasure", "oneOf"], ["$defs", "Process3dMeasureRecipe", "oneOf"]]],
    ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", [["properties", "step", "properties", "measure", "oneOf"]]],
    ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", [["properties", "newMeasure", "oneOf"]]],
];
const edits = [];
const replace = (source, anchor, updated) => {
    assert(anchor && source.split(anchor).length === 2, anchor);
    return source.replace(anchor, updated);
};

for (const [file, projections] of lists) {
    const path = root + file;
    const before = await Bun.file(path).text();
    let after = before;
    for (const at of projections) {
        const isRecipe = at.includes("Process3dMeasureRecipe");
        const key = isRecipe ? "recipe" : "measure";
        const value = isRecipe ? { type: "string", minLength: 1 } : { type: "number", exclusiveMinimum: 0 };
        const itemsAt = document => at.reduce((value, property) => value[property], document);
        const properties = {
            [key]: { const: slug },
            ...Object.fromEntries(lengths.map(name => [name, value])),
            driveHousing: { type: "array", items: value, minItems: 3, maxItems: 3 },
            ...(isRecipe ? {} : { station: { type: "number" } }),
        };
        assert(!itemsAt(JSON.parse(after)).some(value => value.properties[key].const === slug));
        after = applyEdits(after, modify(after, [...at, -1], {
            type: "object", properties, required: Object.keys(properties), additionalProperties: false,
        }, { isArrayInsertion: true, formattingOptions: { insertSpaces: true, tabSize: 2 } }));
        const document = JSON.parse(after);
        const accepts = new Ajv({ strict: false, strictNumbers: true }).compile({
            oneOf: itemsAt(document), $defs: document.$defs,
        });
        const example = isRecipe ? recipe : measure;
        assert(accepts(example), JSON.stringify(accepts.errors));
        assert(!accepts({ ...example, driveHousing: example.driveHousing.slice(1) }));
        assert(!accepts({ ...example, wireDiameter: isRecipe ? "" : 0 }));
        if (!isRecipe) {
            assert(!accepts({ ...measure, pose: {} }));
            assert(!accepts({ ...measure, station: Infinity }));
        }
    }
    edits.push([path, before, after]);
}

for (const scope of ["", "📸️snapshot/"]) {
    const graphPath = root + scope + "🔗️.graphql";
    const protoPath = root + scope + "🛰️.proto";
    const graph = await Bun.file(graphPath).text();
    const proto = await Bun.file(protoPath).text();
    let graphAfter = graph;
    let protoAfter = proto;
    for (const [kind, example, tag] of [["Measure", measure, measureProtoTag], ["MeasureRecipe", recipe, recipeProtoTag]]) {
        const isRecipe = kind === "MeasureRecipe";
        const union = "Process3d" + kind;
        const name = union + rustName;
        const key = isRecipe ? "recipe" : "measure";
        const graphType = isRecipe ? "String" : "Binary64Word";
        const protoType = isRecipe ? "string" : "double";
        const fields = [...lengths, "driveHousing", ...(isRecipe ? [] : ["station"])];
        const graphFields = fields.map(field => field + ": " + (field === "driveHousing" ? "[" + graphType + "!]!" : graphType + "!"));
        const protoFields = fields.map((field, index) =>
            (field === "driveHousing" ? "repeated " : "") + protoType + " " + snake(field) + " = " + (index + 1) + ";");

        const graphAnchor = graphAfter.split("\n").find(line => line.startsWith("union " + union + " = "));
        graphAfter = replace(graphAfter, graphAnchor, graphAnchor + " | " + name)
            + "\ntype " + name + " { " + key + ": String! " + graphFields.join(" ") + " }\n";
        const protoAnchor = protoAfter.split("\n").find(line => line.includes(union + "ChainBarCrosscut chain_bar_crosscut ="));
        protoAfter = replace(protoAfter, protoAnchor, protoAnchor + "\n    " + name + " " + snake(slug) + " = " + tag + ";")
            + "\nmessage " + name + " { " + protoFields.join(" ") + " }\n";

        const parsed = protobuf.parse(protoAfter);
        const type = parsed.root.lookupType(parsed.package + "." + union);
        assert.equal(type.fields[slug].id, tag);
        const payload = { [slug]: Object.fromEntries(fields.map(field => [field, example[field]])) };
        assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()), { defaults: true }), payload);
        assert(parseGraphQL(graphAfter).definitions.some(definition => definition.name?.value === name));
    }
    edits.push([graphPath, graph, graphAfter], [protoPath, proto, protoAfter]);
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await Bun.file(tsPath).text();
let tsAfter = ts;
for (const [name, isRecipe] of [["Process3dMeasure", false], ["Process3dMeasureRecipe", true]]) {
    const key = isRecipe ? "recipe" : "measure";
    const discriminant = key + ':"' + slug + '"';
    const line = tsAfter.split("\n").find(line => line.startsWith("export type " + name + "="));
    const scalar = isRecipe ? "string" : "Binary64";
    const tuple = "[" + [scalar, scalar, scalar].join(",") + "]";
    const fields = [...lengths.map(field => field + ":" + scalar), "driveHousing:" + tuple, ...(isRecipe ? [] : ["station:Binary64"])];
    tsAfter = replace(tsAfter, line, line.slice(0, -1) + "|{" + discriminant + ";" + fields.join(";") + "};");
    if (isRecipe) {
        const anchor = 'default:throw Error("Process3d unknown recipe")';
        const bindings = lengths.map(field => field + ":processText(r." + field + ")");
        const branch = 'case"' + slug + '":{const housing=processArray(r.driveHousing);if(housing.length!==3)throw Error("Invalid diamond-wire motor bindings");return{'
            + [discriminant, ...bindings, "driveHousing:[processText(housing[0]),processText(housing[1]),processText(housing[2])]"].join(",") + "};}";
        tsAfter = replace(tsAfter, anchor, branch + anchor);
    } else {
        const anchor = 'const pose=parseProcess3dPose(r.pose);switch(r.measure)';
        const dimensions = lengths.map(field => field + ":parseBinary64(r." + field + ")").join(",");
        const branch = 'if(r.measure==="' + slug + '"){const d={' + dimensions
            + '},driveHousing=triple(r.driveHousing),station=parseBinary64(r.station);if(Object.hasOwn(r,"pose")||![...Object.values(d),...driveHousing].map(binary64Value).every(v=>Number.isFinite(v)&&v>0)||!Number.isFinite(binary64Value(station)))throw Error("Invalid diamond-wire crosscut");return{'
            + discriminant + ",...d,driveHousing,station};}";
        tsAfter = replace(tsAfter, anchor, branch + anchor);
    }
}
const scalarPath = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalarPath));
const projection = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
const native = {
    measure: slug,
    ...Object.fromEntries(lengths.map(field => [field, binary64(measure[field])])),
    driveHousing: measure.driveHousing.map(binary64),
    station: binary64(measure.station),
};
assert.deepEqual(projection.parseProcess3dMeasure(native), native);
assert.deepEqual(projection.parseProcess3dMeasureRecipe(recipe), recipe);
assert.throws(() => projection.parseProcess3dMeasure({ ...native, wireDiameter: binary64(0) }));
assert.throws(() => projection.parseProcess3dMeasure({ ...native, pose: {} }));
edits.push([tsPath, ts, tsAfter]);
assert(!Bun.argv.includes("--apply"));
export const plannedEdits = edits;
console.log("Verified diamond-wire schema and parser stages across " + edits.length + " projections");

