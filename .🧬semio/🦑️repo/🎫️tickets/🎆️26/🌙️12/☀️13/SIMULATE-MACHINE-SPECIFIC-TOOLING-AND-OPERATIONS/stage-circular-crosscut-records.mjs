import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/";
const subset = root + "🏅️standards/🔖️1/🪆️subsets/✳️any/";
const schema = subset + "🧬️schema/";
const fixture = await Bun.file(new URL("./handheld-circular-crosscut.json", import.meta.url)).json();
const tiltFields = new Set(["tilt"]);
const fields = Object.keys(fixture.cases[0].settings).filter(key => !Array.isArray(fixture.cases[0].settings[key]))
    .map(field => field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase()));
const names = fields.join(", ");
const declaration = type => fields.map(field => field + ": " + type).join(", ");
const kind = "CircularCrosscut";
const planned = [];
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(path, action) {
    const before = await Bun.file(path).text();
    planned.push([path, before, action(before)]);
}
function append(before, term, after) {
    const line = before.split("\n").find(line => line.trimStart().startsWith(term));
    return patch(before, line, line + "\n" + after);
}

await edit(schema + "📸️snapshot/📐️document-records/🦀️.rs", before => {
    let source = append(before, "ColdSawCrosscut {", "    /// 🪚️ Crosscuts certified timber under a portable tilted circular blade and its shoe.\n"
        + "    " + kind + " { " + declaration("f64") + ", motor_size: [f64; 3], motor_offset: [f64; 3], station: f64, feed: [f64; 2] },");
    source = append(source, "ProcessMeasure::ColdSawCrosscut { .. } => \"coldSawCrosscut\"",
        '            ProcessMeasure::' + kind + ' { .. } => "circularCrosscut",');
    return patch(source, " | ProcessMeasure::ColdSawCrosscut { .. }", " | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::" + kind + " { .. }");
});
await edit(schema + "📸️snapshot/🪚️machines-and-catalogs/🦀️.rs", before => {
    let source = append(before, "ColdSawCrosscut,", "    " + kind + ",");
    source = append(source, "ColdSawCrosscut {",
        "    /// ⚙️ Installed bevel, circular wheel, shoe, upper guard, and motor dimensions.\n"
        + "    " + kind + " { " + declaration("String") + ", motor_size: [String; 3], motor_offset: [String; 3] },");
    const dimensions = fields.map(field => "(" + field + ", " + (tiltFields.has(field) ? "Angle" : "Length") + ")").join(", ");
    source = append(source, "Self::ColdSawCrosscut {",
        "            Self::" + kind + " { " + names + ", motor_size, motor_offset } => vec![" + dimensions
        + ", (&motor_size[0], Length), (&motor_size[1], Length), (&motor_size[2], Length), (&motor_offset[0], Length), (&motor_offset[1], Length), (&motor_offset[2], Length)],");
    return append(source, "MeasureRecipe::ColdSawCrosscut { .. } => MeasureKind::ColdSawCrosscut",
        "            MeasureRecipe::" + kind + " { .. } => MeasureKind::" + kind + ",");
});
await edit(root + "🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs", before => {
    const source = patch(before, " | ProcessMeasure::ColdSawCrosscut { .. }", " | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::" + kind + " { .. }");
    return append(source, "MeasureRecipe::ColdSawCrosscut {",
        "        MeasureRecipe::" + kind + " { " + names + ", motor_size, motor_offset } => return [" + names
        + ", &motor_size[0], &motor_size[1], &motor_size[2], &motor_offset[0], &motor_offset[1], &motor_offset[2]].iter().try_fold(0usize, |bytes, part| Ok(bytes.saturating_add(process3d_text_bytes(part)?))),");
});
await edit(schema + "💡️inferences/🦀️.rs", before => {
    let source = append(before, "MeasureRecipe::ColdSawCrosscut {", "        MeasureRecipe::" + kind + " { " + names
        + ", motor_size, motor_offset } => ProcessMeasure::" + kind + " { " + fields.map(field => field + ": value(" + field + ")").join(", ")
        + ", motor_size: motor_size.each_ref().map(|id| value(id)), motor_offset: motor_offset.each_ref().map(|id| value(id)), station: 0.0, feed: [0.0; 2] },");
    const branch = "ProcessMeasure::ColdSawCrosscut { .. }";
    assert.equal(source.split(branch).length, 4);
    return source.replaceAll(branch, branch + " | ProcessMeasure::" + kind + " { .. }");
});
assert(!Bun.argv.includes("--apply"));
console.log("Verified portable circular-saw native records across " + planned.length + " paths");
export { planned as plannedEdits };

