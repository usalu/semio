import assert from "node:assert/strict";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = await Bun.file(new URL("./handheld-circular-crosscut.json", import.meta.url)).json();
const sample = { ...fixture.cases[0], settings: { ...fixture.cases[0].settings, tilt: fixture.cases.find(row => row.id === "beveled-crosscut").settings.tilt } };
const slug = "circularCrosscut";
const positive = Object.keys(sample.settings).filter(key => key !== "tilt" && !Array.isArray(sample.settings[key]));
const tool = [...positive, "tilt", "motorSize", "motorOffset"];
const arrays = new Set(["motorSize", "motorOffset", "feed"]);
const measureFields = [...tool, "station", "feed"];
const measure = { measure: slug, ...sample.settings, station: sample.station, feed: sample.feed };
const recipe = {
    recipe: slug, ...Object.fromEntries(tool.filter(key => !arrays.has(key)).map(key => [key, key])),
    motorSize: ["motorSizeX", "motorSizeY", "motorSizeZ"],
    motorOffset: ["motorOffsetX", "motorOffsetY", "motorOffsetZ"],
};
const snake = value => value.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
const plans = [];
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}

const projections = [
    ["🔣️.json", [["$defs", "Process3dMeasure", "oneOf"], ["$defs", "Process3dMeasureRecipe", "oneOf"]]],
    ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json", [["properties", "step", "properties", "measure", "oneOf"]]],
    ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json", [["properties", "newMeasure", "oneOf"]]],
];
for (const [file, entries] of projections) {
    const path = root + file;
    const before = await Bun.file(path).text();
    let after = before;
    for (const at of entries) {
        const isRecipe = at.includes("Process3dMeasureRecipe");
        const selected = isRecipe ? recipe : measure;
        const key = isRecipe ? "recipe" : "measure";
        const fields = isRecipe ? tool : measureFields;
        const scalar = field => {
            if (isRecipe) return { type: "string", minLength: 1 };
            if (positive.includes(field) || field === "motorSize") return { type: "number", exclusiveMinimum: 0 };
            if (field === "tilt") return { type: "number", minimum: 0, maximum: Math.PI / 4 };
            return { type: "number" };
        };
        const property = field => {
            const size = field === "feed" ? 2 : 3;
            return arrays.has(field) ? { type: "array", minItems: size, maxItems: size, items: scalar(field) } : scalar(field);
        };
        const properties = { [key]: { const: slug }, ...Object.fromEntries(fields.map(field => [field, property(field)])) };
        after = applyEdits(after, modify(after, [...at, -1], {
            type: "object", properties, required: Object.keys(properties), additionalProperties: false,
        }, { isArrayInsertion: true, formattingOptions: { insertSpaces: true, tabSize: 2 } }));
        const document = JSON.parse(after);
        const accepts = new Ajv({ strict: false, strictNumbers: true }).compile({
            oneOf: at.reduce((value, property) => value[property], document), $defs: document.$defs,
        });
        assert(accepts(selected), JSON.stringify(accepts.errors));
        assert(!accepts({ ...selected, motorOffset: selected.motorOffset.slice(1) }));
        if (!isRecipe) {
            assert(!accepts({ ...selected, kerf: 0 }));
            assert(!accepts({ ...selected, tilt: 0.9 }));
            assert(!accepts({ ...selected, pose: {} }));
        }
    }
    plans.push([path, before, after]);
}

for (const scope of ["", "📸️snapshot/"]) {
    const graphPath = root + scope + "🔗️.graphql";
    const protoPath = root + scope + "🛰️.proto";
    const graph = await Bun.file(graphPath).text();
    const proto = await Bun.file(protoPath).text();
    let graphAfter = graph;
    let protoAfter = proto;
    for (const [kind, example, tag] of [["Measure", measure, 27], ["MeasureRecipe", recipe, 30]]) {
        const isRecipe = kind === "MeasureRecipe";
        const union = "Process3d" + kind;
        const name = union + "CircularCrosscut";
        const key = isRecipe ? "recipe" : "measure";
        const graphType = isRecipe ? "String" : "Binary64Word";
        const protoType = isRecipe ? "string" : "double";
        const fields = isRecipe ? tool : measureFields;
        const graphFields = fields.map(field => field + ": " + (arrays.has(field) ? "[" + graphType + "!]!" : graphType + "!"));
        const protoFields = fields.map((field, index) =>
            (arrays.has(field) ? "repeated " : "") + protoType + " " + snake(field) + " = " + (index + 1) + ";");

        const graphAnchor = graphAfter.split("\n").find(line => line.startsWith("union " + union + " = "));
        graphAfter = patch(graphAfter, graphAnchor, graphAnchor + " | " + name)
            + "\ntype " + name + " { " + key + ": String! " + graphFields.join(" ") + " }\n";
        const structure = protobuf.parse(protoAfter);
        const old = structure.root.lookupType(structure.package + "." + union);
        const lastField = old.fieldsArray.reduce((result, field) => field.id > result.id ? field : result);
        const protoAnchor = protoAfter.split("\n").find(line => line.includes(" " + snake(lastField.name) + " = " + lastField.id + ";"));
        protoAfter = patch(protoAfter, protoAnchor, protoAnchor + "\n    " + name + " " + snake(slug) + " = " + tag + ";")
            + "\nmessage " + name + " { " + protoFields.join(" ") + " }\n";
        const parsed = protobuf.parse(protoAfter);
        const type = parsed.root.lookupType(parsed.package + "." + union);
        assert.equal(type.fields[slug].id, tag);
        const payload = { [slug]: Object.fromEntries(fields.map(field => [field, example[field]])) };
        assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()), { defaults: true }), payload);
        assert(parseGraphQL(graphAfter).definitions.some(definition => definition.name?.value === name));
    }
    plans.push([graphPath, graph, graphAfter], [protoPath, proto, protoAfter]);
}

const tsPath = root + "📸️snapshot/🟦️.ts";
const ts = await Bun.file(tsPath).text();
let tsAfter = ts;
for (const [name, isRecipe] of [["Process3dMeasure", false], ["Process3dMeasureRecipe", true]]) {
    const key = isRecipe ? "recipe" : "measure";
    const discriminant = key + ':"' + slug + '"';
    const line = tsAfter.split("\n").find(line => line.startsWith("export type " + name + "="));
    const scalar = isRecipe ? "string" : "Binary64";
    const tuple = n => "[" + Array(n).fill(scalar).join(",") + "]";
    const fields = (isRecipe ? tool : measureFields)
        .map(field => field + ":" + (arrays.has(field) ? tuple(field === "feed" ? 2 : 3) : scalar));
    tsAfter = patch(tsAfter, line, line.slice(0, -1) + "|{" + discriminant + ";" + fields.join(";") + "};");
    if (isRecipe) {
        const anchor = 'default:throw Error("Process3d unknown recipe")';
        const bindings = [...positive, "tilt"].map(field => field + ":processText(r." + field + ")");
        const branch = 'case"' + slug + '":{const size=processArray(r.motorSize),offset=processArray(r.motorOffset);'
            + 'if(size.length!==3||offset.length!==3)throw Error("Invalid circular saw motor bindings");return{'
            + [discriminant, ...bindings, "motorSize:[processText(size[0]),processText(size[1]),processText(size[2])]",
                "motorOffset:[processText(offset[0]),processText(offset[1]),processText(offset[2])]"].join(",") + "};}";
        tsAfter = patch(tsAfter, anchor, branch + anchor);
    } else {
        const anchor = 'const pose=parseProcess3dPose(r.pose);switch(r.measure)';
        const dimensions = positive.map(field => field + ":parseBinary64(r." + field + ")").join(",");
        const branch = 'if(r.measure==="' + slug + '"){const d={' + dimensions
            + '},motorSize=triple(r.motorSize),motorOffset=triple(r.motorOffset),station=parseBinary64(r.station),tilt=parseBinary64(r.tilt),raw=processArray(r.feed);'
            + 'if(raw.length!==2)throw Error("Invalid circular saw feed");const feed:[Binary64,Binary64]=[parseBinary64(raw[0]),parseBinary64(raw[1])];const angle=binary64Value(tilt);'
            + 'if(Object.hasOwn(r,"pose")||![...Object.values(d),...motorSize].map(binary64Value).every(v=>Number.isFinite(v)&&v>0)||'
            + '![station,tilt,...feed,...motorOffset].map(binary64Value).every(Number.isFinite)||angle<0||angle>Math.PI/4||binary64Value(feed[1])<=binary64Value(feed[0]))'
            + 'throw Error("Invalid portable circular crosscut");return{' + discriminant + ",...d,tilt,motorSize,motorOffset,station,feed};}";
        tsAfter = patch(tsAfter, anchor, branch + anchor);
    }
}
const scalarPath = import.meta.resolve("@semio-tech/framework/value/ieee754");
const source = new Bun.Transpiler({ loader: "ts" }).transformSync(tsAfter.replaceAll("@semio-tech/framework/value/ieee754", scalarPath));
const projection = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
const native = {
    measure: slug,
    ...Object.fromEntries(measureFields.map(field => [field, arrays.has(field) ? measure[field].map(binary64) : binary64(measure[field])])),
};
assert.deepEqual(projection.parseProcess3dMeasure(native), native);
assert.deepEqual(projection.parseProcess3dMeasureRecipe(recipe), recipe);
assert.throws(() => projection.parseProcess3dMeasure({ ...native, tilt: binary64(1) }));
assert.throws(() => projection.parseProcess3dMeasure({ ...native, pose: {} }));
assert.throws(() => projection.parseProcess3dMeasure({ ...native, feed: [binary64(0), binary64(-1)] }));
plans.push([tsPath, ts, tsAfter]);
assert(!Bun.argv.includes("--apply"));
console.log("Verified circular crosscut wire and parser across " + plans.length + " projections");
export { plans as plannedEdits };

