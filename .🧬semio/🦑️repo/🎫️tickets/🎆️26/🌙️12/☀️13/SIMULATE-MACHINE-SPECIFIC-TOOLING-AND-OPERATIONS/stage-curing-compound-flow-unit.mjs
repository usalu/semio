import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";

const base = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const read = file => globalThis.curingCompoundPrefix?.get(file) ?? readDisk(file,"utf8");
const once = (source, anchor, next) => {
    assert.equal(source.split(anchor).length,2,anchor);
    return source.replace(anchor, () => next);
};
const edits = [];
async function edit(file, change) {
    const path = base + file;
    const before = await read(path);
    edits.push([path, before, change(before)]);
}

for (const parent of ["🧬️schema/", "🧬️schema/📸️snapshot/"]) {
    await edit(parent + "🔗️.graphql", source => {
        const updated = once(source, "PRESSURE FORCE MASS }", "PRESSURE FORCE MASS VOLUME_FLOW }");
        assert(parseGraphQL(updated).definitions.some(value => value.name?.value === "Process3dParameterUnit" &&
            value.values?.some(value => value.name.value === "VOLUME_FLOW")));
        return updated;
    });
    await edit(parent + "🛰️.proto", source => {
        const before = "  PROCESS3D_PARAMETER_UNIT_MASS = 10;";
        const updated = once(source, before, before + "\n  PROCESS3D_PARAMETER_UNIT_VOLUME_FLOW = 11;");
        const parsed = protobuf.parse(updated);
        const unit = parsed.root.lookupEnum(parsed.package + ".Process3dParameterUnit");
        assert.equal(unit.values.PROCESS3D_PARAMETER_UNIT_VOLUME_FLOW, 11);
        return updated;
    });
}
for (const file of [
    "🧬️schema/🔣️.json",
    "🧬️schema/🧬️mutations/🏭create-machine/🧬️schema/🔣️.json",
    "🧬️schema/🧬️mutations/🔁replace-machine/🧬️schema/🔣️.json",
]) {
    await edit(file, source => {
        const parsed = JSON.parse(source);
        const matches = [];
        function walk(value, location) {
            if (!value || typeof value !== "object") return;
            if (Array.isArray(value.enum) && value.enum.includes("mass") && value.enum.includes("force")) {
                matches.push([...location, "enum"]);
            }
            for (const [part, child] of Object.entries(value)) walk(child, [...location, Array.isArray(value) ? Number(part) : part]);
        }
        walk(parsed, []);
        assert.equal(matches.length, 1, file);
        const updated = applyEdits(source,modify(source,[...matches[0], -1],"volumeFlow",{
            isArrayInsertion: true, formattingOptions: {insertSpaces: true, tabSize: 2},
        }));
        const values = matches[0].reduce((owner, part) => owner[part], JSON.parse(updated));
        const accepts = new Ajv().compile({enum: values});
        assert(accepts("volumeFlow"));
        assert(!accepts("flow"));
        return updated;
    });
}
await edit("🧬️schema/📸️snapshot/🟦️.ts", source => {
    source = once(source, '|"force"|"mass";', '|"force"|"mass"|"volumeFlow";');
    return once(source, '"force","mass"];', '"force","mass","volumeFlow"];');
});
await edit("🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts", source =>
    once(source, '"force","mass"],"parameter unit"', '"force","mass","volumeFlow"],"parameter unit"'));

await edit("🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs", source => {
    source = once(source, "    Mass,\n}", "    Mass,\n    VolumeFlow,\n}");
    source = once(source, '            ParameterUnit::Mass => "mass",', '            ParameterUnit::Mass => "mass",\n            ParameterUnit::VolumeFlow => "volumeFlow",');
    return once(source, '                "mass" => Ok(ParameterUnit::Mass),', '                "mass" => Ok(ParameterUnit::Mass),\n                "volumeFlow" => Ok(ParameterUnit::VolumeFlow),');
});
await edit("🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs", source => {
    source = once(source, '        ParameterUnit::Mass => "mass",', '        ParameterUnit::Mass => "mass",\n        ParameterUnit::VolumeFlow => "volumeFlow",');
    return once(source, '        "mass" => Ok(ParameterUnit::Mass),', '        "mass" => Ok(ParameterUnit::Mass),\n        "volumeFlow" => Ok(ParameterUnit::VolumeFlow),');
});
await edit("🧬️schema/💡️inferences/🦀️.rs", source =>
    once(source, '        ParameterUnit::Mass => format!("{}kg", trimmed(value, 2)),',
        '        ParameterUnit::Mass => format!("{}kg", trimmed(value, 2)),\n        ParameterUnit::VolumeFlow => format!("{}mL/s", trimmed(value * 1.0e6, 2)),'));
await edit("✏️editor/📌️panels/👁️preview/🦀️.rs", source => {
    source = once(source, '        ParameterUnit::Mass => Some("kg"),', '        ParameterUnit::Mass => Some("kg"),\n        ParameterUnit::VolumeFlow => Some("mL/s"),');
    source = once(source, ' | ParameterUnit::Mass => 1.0,', ' | ParameterUnit::Mass => 1.0,\n        ParameterUnit::VolumeFlow => 1.0e6,');
    return once(source, ' | ParameterUnit::Mass => 2,', ' | ParameterUnit::Mass | ParameterUnit::VolumeFlow => 2,');
});
await edit("🧬️schema/💡️inferences/🧪️tests/🔬️rules/🦀️.rs", source => {
    source = once(source, '        ParameterUnit::Mass => "mass",', '        ParameterUnit::Mass => "mass",\n        ParameterUnit::VolumeFlow => "volumeFlow",');
    return once(source, '    assert_eq!(format_unit_value(2.5, ParameterUnit::Mass), "2.5kg");',
        '    assert_eq!(format_unit_value(2.5, ParameterUnit::Mass), "2.5kg");\n    assert_eq!(format_unit_value(0.00005, ParameterUnit::VolumeFlow), "50mL/s");');
});

for (const [path,,value] of edits) {
    if (path.endsWith(".ts")) new Bun.Transpiler({loader: "ts"}).transformSync(value);
    if (!path.endsWith(".rs")) continue;
    const format = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {
        stdin: Buffer.from(value), stdout: "ignore", stderr: "pipe",
    });
    assert.equal(format.exitCode, 0, path + " " + format.stderr.toString());
}
export const plannedEdits = edits;
console.log("Volume flow m³/s storage and mL/s presentation dry-checked across " + edits.length + " paths.");
