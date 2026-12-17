import assert from "node:assert/strict";

const readSource = path => globalThis.drumPlanerMiterPrefix?.get(path) ?? Bun.file(path).text();
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const plans = [];
const kinds = ["ThicknesserPass", "JointerPass"];
const measures = kinds.map(kind => "ProcessMeasure::" + kind + " { .. }").join(" | ");
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(part, action) {
    const path = root + part;
    const before = await readSource(path);
    plans.push([path, before, action(before)]);
}
function addVariant(before, selector, extra) {
    const position = before.indexOf(selector);
    assert(position >= 0, selector);
    return before.slice(0, position) + extra + before.slice(position);
}
await edit("🎮️commands/🔎️inspector/🦀️.rs", before => {
    const anchor = " | ProcessMeasure::CircularCrosscut { .. }";
    assert.equal(before.split(anchor).length, 4);
    return before.replaceAll(anchor, anchor + " | " + measures);
});
await edit("📌️panels/🗿️artifact/🦀️.rs", before => {
    const source = addVariant(before, "            ProcessMeasure::CircularCrosscut { .. } => TreeMeasureKind::CircularCrosscut,",
        kinds.map(kind => "            ProcessMeasure::" + kind + " { .. } => TreeMeasureKind::" + kind + ",\n").join(""));
    return addVariant(source, '        TreeMeasureKind::CircularCrosscut => "scissors",',
        kinds.map(kind => '        TreeMeasureKind::' + kind + ' => "layers",\n').join(""));
});
await edit("📌️panels/👁️preview/🦀️.rs", before =>
    addVariant(before, "        ProcessMeasure::CircularCrosscut {radius,kerf,tilt,station,..}",
        '        ProcessMeasure::ThicknesserPass {radius,width,depth,feed,..} | ProcessMeasure::JointerPass {radius,width,depth,feed,..} => '
        + 'format!("Ø {} mm · {} mm · {} mm · {} mm",millimetres(2.0*radius),millimetres(*width),millimetres(*depth),millimetres(feed[1]-feed[0])),\n'));
await edit("📌️panels/🛍️catalogue/🦀️.rs", before => {
    let source = patch(before, "    let geometry_checked = spot_weld",
        "    let planer = matches!(&capability.recipe, MeasureRecipe::ThicknesserPass { .. } | MeasureRecipe::JointerPass { .. });\n    let geometry_checked = planer || spot_weld");
    source = addVariant(source, "        MeasureRecipe::CircularCrosscut { .. } if !aligned_box",
        "        MeasureRecipe::ThicknesserPass { .. } | MeasureRecipe::JointerPass { .. } if !aligned_box || material != Some(StockMaterial::Timber) => Some(labels.requires_timber_stock.as_str()),\n");
    return addVariant(source, '    if circular { summary = format!', '    if planer { summary = format!("{} · {summary}", labels.planer_pick.as_str()); }\n');
});
await edit("📌️panels/🔍️inspection/🦀️.rs", before => {
    const anchor = "        ProcessMeasure::CircularCrosscut {radius,kerf,exposure,tilt,travel,";
    const common = [
        ["radius", "Drum radius", "Wellenradius"], ["width", "Cutter width", "Messerwellenbreite"],
        ["depth", "Depth of cut", "Spanabnahme"], ["remaining_web", "Remaining web", "Reststärke"],
        ["axis_x", "Drum axis X", "Wellenachse X"], ["travel", "Feed travel limit", "Vorschubgrenze"],
        ["bed_half_width", "Bed half width", "Halbe Tischbreite"],
    ];
    const thicknesser = [
        ["base_support", "Bed support length", "Tischauflagenlänge"], ["roller_radius", "Roller radius", "Walzenradius"],
        ["roller_width", "Roller width", "Walzenbreite"], ["roller_travel", "Roller travel", "Walzenhub"],
        ["hood_height", "Hood height", "Haubenhöhe"], ["hood_width", "Hood width", "Haubenbreite"], ["hood_length", "Hood length", "Haubenlänge"],
    ];
    const jointer = [
        ["table_clearance", "Table throat half length", "Halbe Tischschlitzlänge"],
        ["minimum_support", "Minimum table contact", "Minimale Tischauflage"], ["fence_x", "Fence X", "Anschlag X"],
        ["fence_height", "Fence height", "Anschlaghöhe"], ["guard_overhang", "Guard overhang", "Haubenüberstand"],
        ["guard_height", "Guard height", "Schutzhaubenhöhe"], ["guard_length", "Guard length", "Schutzhaubenlänge"],
    ];
    const render = ([kind, scalars, pairs]) => {
        const ids = [...scalars.map(([field]) => field), ...pairs.map(([field]) => field)];
        const fields = scalars.map(([field, en, de]) =>
            '            push_field(&mut fields,"process3d-play-inspector.step.planer-' + field.replaceAll("_", "-")
            + '",if labels.is_de(){' + JSON.stringify(de) + '}else{' + JSON.stringify(en) + '},*' + field + ');');
        const coordinates = pairs.flatMap(([field, ends]) => ends.map(([en, de], index) =>
            '            push_field(&mut fields,"process3d-play-inspector.step.planer-' + field.replaceAll("_", "-") + "-" + index
            + '",if labels.is_de(){' + JSON.stringify(de) + '}else{' + JSON.stringify(en) + '},' + field + "[" + index + "]);"));
        return "        ProcessMeasure::" + kind + " {" + ids.join(",") + ",..} => {\n" + [...fields, ...coordinates].join("\n") + "\n        }\n";
    };
    const feed = ["feed", [["Feed start Y", "Vorschubanfang Y"], ["Feed end Y", "Vorschubende Y"]]];
    return addVariant(before, anchor, render(["ThicknesserPass", [...common, ...thicknesser],
        [["roller_offsets", [["Outfeed roller offset", "Auslaufwalzenversatz"], ["Infeed roller offset", "Einlaufwalzenversatz"]]], feed]])
        + render(["JointerPass", [...common, ...jointer],
            [["table_lengths", [["Outfeed table length", "Auslauftischlänge"], ["Infeed table length", "Einlauftischlänge"]]], feed]]));
});
assert(!Bun.argv.includes("--apply"));
console.log("Verified drum planer inspection, capability and artifact views");
export { plans as plannedEdits };

