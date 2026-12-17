import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";

const product = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/";
const schema = product + "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const fixture = await Bun.file(import.meta.dir + "/curing-compound-spray.json").json();
const bindings = Object.keys(fixture.setup).map(name => name.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase()));
const names = bindings.join(", ");
const declares = scalar => bindings.map(name => name + ": " + (name === "chassis_size" ? "[" + scalar + "; 3]" : scalar)).join(", ");
const slug = "curingCompoundSpray";
const edits = [];
const once = (source, anchor, next) => {
    assert(anchor);
    assert.equal(source.split(anchor).length,2,anchor);
    return source.replace(anchor, () => next);
};
const afterLine = (source, start, addition) => {
    const line = source.split("\n").find(value => value.trimStart().startsWith(start));
    return once(source,line,line + "\n" + addition);
};
async function edit(path, change) {
    const before = await (globalThis.curingCompoundPrefix?.get(path) ?? readDisk(path,"utf8"));
    edits.push([path,before,change(before)]);
}
await edit(schema + "📸️snapshot/📐️document-records/🦀️.rs", source => {
    source = afterLine(source, "BiscuitJoinerSlot {", "    /// 🌫️ Deposits wet membrane on a declared ready fresh-concrete top face.\n" +
        "    CuringCompoundSpray { " + declares("f64") + ", datum: [f64; 3], surface_ready: bool },");
    source = afterLine(source, 'ProcessMeasure::BiscuitJoinerSlot { .. } => "biscuitJoinerSlot",',
        '            ProcessMeasure::CuringCompoundSpray { .. } => "' + slug + '",');
    const exclusion = " | ProcessMeasure::BiscuitJoinerSlot { .. }";
    return once(source, exclusion, exclusion + " | ProcessMeasure::CuringCompoundSpray { .. }");
});
await edit(schema + "📸️snapshot/🪚️machines-and-catalogs/🦀️.rs", source => {
    source = afterLine(source, "BiscuitJoinerSlot,", "    CuringCompoundSpray,");
    source = afterLine(source, "BiscuitJoinerSlot {", "    /// 🧴️ Metered sprayer and membrane settings for one known fan pass.\n" +
        "    CuringCompoundSpray { " + declares("String") + " },");
    const units = {delay: "Duration", fan: "Angle", flow: "ParameterUnit::VolumeFlow", speed: "Speed", efficiency: "ParameterUnit::Ratio"};
    const required = bindings.flatMap(name => name === "chassis_size" ? [0,1,2].map(index => "(&chassis_size[" + index + "], Length)") :
        ["(" + name + ", " + (units[name] ?? "Length") + ")"]);
    source = afterLine(source, "Self::BiscuitJoinerSlot {", "            Self::CuringCompoundSpray { " + names + " } => vec![" + required.join(", ") + "],");
    source = afterLine(source, "MeasureRecipe::BiscuitJoinerSlot {", "        MeasureRecipe::CuringCompoundSpray { " + names +
        " } => ProcessMeasure::CuringCompoundSpray { " + bindings.map(name => name + ": " +
            (name === "chassis_size" ? "chassis_size.each_ref().map(|id| value(id))" : "value(" + name + ")")).join(", ") +
        ", datum: position.unwrap_or([0.0; 3]), surface_ready: false },");
    return afterLine(source, "MeasureRecipe::BiscuitJoinerSlot { .. } =>", "            MeasureRecipe::CuringCompoundSpray { .. } => MeasureKind::CuringCompoundSpray,");
});
await edit(schema + "💡️inferences/🦀️.rs", source => {
    const anchor = "ProcessMeasure::BiscuitJoinerSlot { .. }";
    assert.equal(source.split(anchor).length,3);
    return source.replaceAll(anchor,anchor + " | ProcessMeasure::CuringCompoundSpray { .. }");
});
await edit(product + "🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs", source => {
    const anchor = " | ProcessMeasure::BiscuitJoinerSlot { .. }";
    source = once(source,anchor,anchor + " | ProcessMeasure::CuringCompoundSpray { .. }");
    const parts = bindings.flatMap(item => item === "chassis_size" ? [0,1,2].map(index => "&chassis_size[" + index + "]") : [item]);
    return afterLine(source,"MeasureRecipe::BiscuitJoinerSlot {","        MeasureRecipe::CuringCompoundSpray { " + names +
        " } => return [" + parts.join(", ") + "].iter().try_fold(0usize, |bytes, part| Ok(bytes.saturating_add(process3d_text_bytes(part)?))),");
});
for (const [path,,after] of edits) {
    const fmt = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {
        stdin: Buffer.from(after), stdout: "ignore", stderr: "pipe",
    });
    assert.equal(fmt.exitCode, 0, path + " " + fmt.stderr.toString());
}
export const plannedEdits = edits;
console.log("Curing compound native measures and typed recipe bindings verified for " + edits.length + " paths.");
