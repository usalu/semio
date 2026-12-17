import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const sqlite = root + "🚪️io/🪶️sqlite/📸️snapshot/";
const contract = await Bun.file(new URL("./diamond-wire-contract.json", import.meta.url)).json();
const { slug, positiveLengthFields: lengths, housingFields, measureSqliteTable: measureTable, recipeSqliteTable: recipeTable } = contract;
const snake = value => value.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
const names = lengths.map(snake);
const namedColumns = [...lengths, ...housingFields].map(snake);
const columns = [...namedColumns, "station"];
const count = columns.length;
const measureWidth = 2 + count * 3;
const recipeWidth = 2 + namedColumns.length;
const kind = "DiamondWireCrosscut";
const planned = [];
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(path, action) {
    const before = await Bun.file(path).text();
    planned.push([path, before, action(before)]);
}
function beforeFirst(source, anchor, next) {
    const index = source.indexOf(anchor);
    assert(index >= 0, anchor);
    return source.slice(0, index) + next + source.slice(index);
}
function precede(source, anchor, next) {
    return patch(source, anchor, next + anchor);
}
const fields = names.join(", ");
const housing = housingFields.map((_, index) => "drive_housing[" + index + "]");
const header = "ProcessMeasure::" + kind + " { " + fields + ", drive_housing, station }";
const recipeHeader = "MeasureRecipe::" + kind + " { " + fields + ", drive_housing }";
const measures = [...names.map(name => "*" + name), ...housing, "*station"];
const bind = (fields, fieldValue) => fields.map((field, index) => snake(field) + ": " + fieldValue(field, index)).join(", ");

await edit(root + "🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs", before => {
    const noPose = " | ProcessMeasure::ChainBarCrosscut { .. } => None,";
    assert.equal(before.split(noPose).length, 3);
    let source = before.replaceAll(noPose, " | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::" + kind + " { .. } => None,");
    const keys = [...lengths, ...housingFields, "station"];
    const values = [...names, ...housing.map(field => "&" + field), "station"];
    source = beforeFirst(source, "        ProcessMeasure::ChainBarCrosscut {", "        " + header + " => {\n"
        + "            for (key, value) in [" + keys.map((key, index) => '("' + key + '", ' + values[index] + ")").join(", ") + "] {\n"
        + "                params.push(FlowParam { key: key.into(), value: value.to_string() });\n"
        + "            }\n        }\n");
    const positive = field => 'required_positive("' + field + '")?';
    return precede(source, '        "chainBarCrosscut" =>', '        "' + slug + '" => {\n'
        + '            if node.params.iter().any(|p| p.key.starts_with("pose")) { return Err("diamond-wire crosscut has no pose".into()); }\n'
        + "            ProcessMeasure::" + kind + " { " + bind(lengths, positive) + ", drive_housing: ["
        + housingFields.map(positive).join(", ") + '], station: required_finite("station")? }\n        }\n');
});
await edit(sqlite + "🗄️.sql", before => before
    + "CREATE TABLE process3_measure_diamond_wire_crosscut (id INTEGER PRIMARY KEY, measure_id INTEGER NOT NULL REFERENCES process3_measure(id), "
    + columns.map(column => column + " REAL").join(", ") + ", "
    + columns.map(column => column + "_ieee754_bits INTEGER NOT NULL, " + column + "_numeric_class TEXT NOT NULL").join(", ") + ");\n"
    + "CREATE TABLE process3_recipe_diamond_wire_crosscut (id INTEGER PRIMARY KEY, capability_id INTEGER NOT NULL REFERENCES process3_capability(id), "
    + namedColumns.map(column => column + " TEXT NOT NULL").join(", ") + ");\n");

await edit(sqlite + "🦀️.rs", before => {
    let source = patch(before, '    ("process3_recipe_chain_bar_crosscut", 16),',
        '    ("process3_recipe_chain_bar_crosscut", 16),\n    ("process3_measure_diamond_wire_crosscut", ' + measureWidth
        + '),\n    ("process3_recipe_diamond_wire_crosscut", ' + recipeWidth + "),");
    source = precede(source, "const CHAIN_BAR: [FloatColumn; 16]", "const DIAMOND_WIRE: [FloatColumn; " + count + "] = ["
        + columns.map((_, index) => "FloatColumn::Binary64(" + (index + 2) + ")").join(", ") + "];\n");
    source = patch(source, "        73 => &CHAIN_BAR,", "        73 => &CHAIN_BAR,\n        " + measureTable + " => &DIAMOND_WIRE,");
    source = patch(source, '        MeasureRecipe::ChainBarCrosscut { .. } => "chainBarCrosscut",',
        '        MeasureRecipe::ChainBarCrosscut { .. } => "chainBarCrosscut",\n        MeasureRecipe::' + kind + ' { .. } => "' + slug + '",');
    source = beforeFirst(source, "        MeasureRecipe::ChainBarCrosscut {", "        " + recipeHeader + " => {\n"
        + "            put(out, " + recipeTable + ", &[Cell::Integer(owner), " + [
            ...names.map(name => "Cell::Text(" + name + ")"), ...housing.map(name => "Cell::Text(&" + name + ")"),
        ].join(", ") + "])?;\n        }\n");
    source = beforeFirst(source, "            ProcessMeasure::ChainBarCrosscut {", "            " + header + " => {\n"
        + "                put(&mut out, " + measureTable + ", &[Cell::Integer(measure), "
        + measures.map(name => "Cell::Real(" + name + ")").join(", ") + "])?;\n            }\n");
    const text = column => "text(row, " + (column + 2) + ", c)?";
    source = precede(source, '        "chainBarCrosscut" =>', '        "' + slug + '" => {\n'
        + "            let row = rows.one(" + recipeTable + ", parent, c)?;\n"
        + "            MeasureRecipe::" + kind + " { " + bind(lengths, (_, index) => text(index)) + ", drive_housing: ["
        + housingFields.map((_, index) => text(lengths.length + index)).join(", ") + "] }\n        }\n");
    const scalar = column => "scalar(row, " + (column + 2) + ", &DIAMOND_WIRE, c)?";
    return patch(source, '        let measure = if measure.text(2)?=="chainBarCrosscut" {',
        '        let measure = if measure.text(2)?=="' + slug + '" {\n'
        + '            if !rows.children(28, measure.rowid, false, c)?.is_empty() { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "diamond-wire crosscut has no pose")); }\n'
        + "            let row = rows.one(" + measureTable + ", measure.rowid, c)?;\n"
        + "            ProcessMeasure::" + kind + " { " + bind(lengths, (_, index) => scalar(index)) + ", drive_housing: ["
        + housingFields.map((_, index) => scalar(lengths.length + index)).join(", ") + "], station: " + scalar(count - 1) + " }\n"
        + '        } else if measure.text(2)?=="chainBarCrosscut" {');
});

await edit(sqlite + "🟦️.ts", before => {
    let source = patch(before, '"process3_recipe_chain_bar_crosscut"]as const',
        '"process3_recipe_chain_bar_crosscut","process3_measure_diamond_wire_crosscut","process3_recipe_diamond_wire_crosscut"]as const');
    source = patch(source, ",51,16];", ",51,16," + measureWidth + "," + recipeWidth + "];");
    const float = "73:Array.from({length:16},(_,i)=>({index:i+3,width:64 as const}))";
    source = patch(source, float, float + "," + measureTable + ":Array.from({length:" + count + "},(_,i)=>({index:i+2,width:64 as const}))");
    source = precede(source, 'case"chainBarCrosscut":await put(74,', 'case"' + slug + '":await put(' + recipeTable
        + ",[id," + lengths.map(field => "v." + field).join(",") + ",...v.driveHousing]);break;");
    source = patch(source, '&&step.measure.measure!=="chainBarCrosscut")await poseRow',
        '&&step.measure.measure!=="chainBarCrosscut"&&step.measure.measure!=="' + slug + '")await poseRow');
    source = precede(source, 'case"chainBarCrosscut":await put(73,', 'case"' + slug + '":await put(' + measureTable + ",[measure,"
        + lengths.map(field => "bits(step.measure." + field + ")").join(",") + ",...step.measure.driveHousing.map(bits),bits(step.measure.station)]);break;");
    const values = get => lengths.map((field, index) => field + ":" + get(index + 2)).join(",");
    const body = get => "driveHousing:[" + housingFields.map((_, index) => get(lengths.length + index + 2)).join(",") + "]";
    const text = column => "t(r," + column + ")";
    source = precede(source, 'case"chainBarCrosscut":{const r=this.one(74,id)!', 'case"' + slug + '":{const r=this.one('
        + recipeTable + ",id)!;return{recipe," + values(text) + "," + body(text) + "}}");
    const floatAt = column => "f(r," + column + "," + measureTable + ")";
    return precede(source, 'if(t(m,2)==="chainBarCrosscut"){', 'if(t(m,2)==="' + slug + '"){'
        + 'if(rows.one(28,m.rowid,false))throw Error("diamond-wire crosscut has no pose");const r=rows.one(' + measureTable
        + ',m.rowid)!,enabled=i(step,6);if(enabled!==0n&&enabled!==1n)throw Error("Process3d boolean differs");'
        + 'stepPayloads.push({id:t(step,3),label:t(step,4),input:t(step,5),enabled:enabled===1n,origin:origin?{machineId:t(origin,2),capabilityId:t(origin,3)}:undefined,measure:{measure:"'
        + slug + '",' + values(floatAt) + "," + body(floatAt) + ",station:" + floatAt(count + 1) + "}});continue}");
});

await edit(sqlite + "🧮️semantic/🦀️.rs", before => {
    let source = precede(before, "MeasureRecipe::ChainBarCrosscut{family", recipeHeader + "=>s.texts(["
        + [...names, ...housing].map(name => name + ".as_str()").join(",") + "])?,");
    source = precede(source, "ProcessMeasure::ChainBarCrosscut{family", header + "=>{s.add(" + count * 8 + ")?;for value in ["
        + measures.join(",") + "]{s.float(value)?;}},");
    source = precede(source, '"chain-bar-crosscut"=>("chainBarCrosscut",0),', '"diamond-wire-crosscut"=>("' + slug + '",0),');
    source = precede(source, 'if tag=="chain-bar-crosscut"{', 'if tag=="diamond-wire-crosscut"{for id in 0..' + lengths.length
        + '{texts(&mut s,recipe,&[id])?;}let F::Tuple(v)=field(recipe,' + lengths.length
        + ')? else{return Err(invalid())};if v.len()!=3{return Err(invalid())}for value in v{s.text(text(value)?)?;}}');
    source = precede(source, '"chain-bar-crosscut"=>"chainBarCrosscut",', '"diamond-wire-crosscut"=>"' + slug + '",');
    return precede(source, '"chain-bar-crosscut"=>{let family=', '"diamond-wire-crosscut"=>{s.add(' + count * 8
        + ')?;for id in 0..' + lengths.length + '{float(&mut s,field(m,id)?)?;}let F::Tuple(v)=field(m,' + lengths.length
        + ')? else{return Err(invalid())};if v.len()!=3{return Err(invalid())}for value in v{float(&mut s,value)?;}float(&mut s,field(m,'
        + (lengths.length + 1) + ')?)?;},');
});

assert(!Bun.argv.includes("--apply"));
export const plannedEdits = planned;
console.log("Verified diamond-wire Flow and SQLite staging across " + planned.length + " paths");

