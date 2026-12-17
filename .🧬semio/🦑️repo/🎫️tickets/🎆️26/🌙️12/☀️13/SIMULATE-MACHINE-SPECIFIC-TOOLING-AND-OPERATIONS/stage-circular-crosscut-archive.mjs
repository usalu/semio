import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const sqlite = root + "🚪️io/🪶️sqlite/📸️snapshot/";
const fixture = await Bun.file(new URL("./handheld-circular-crosscut.json", import.meta.url)).json();
const sample = fixture.cases.find(row => row.id === "beveled-crosscut");
const settings = { ...fixture.cases[0].settings, ...sample.settings };
const slug = "circularCrosscut";
const kind = "CircularCrosscut";
const measureTable = 81;
const recipeTable = 82;
const keys = Object.keys(settings).filter(field => !Array.isArray(settings[field]));
const snake = value => value.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
const names = keys.map(snake);
const sizeKeys = ["motorSizeX", "motorSizeY", "motorSizeZ"];
const offsetKeys = ["motorOffsetX", "motorOffsetY", "motorOffsetZ"];
const feedKeys = ["feedStart", "feedEnd"];
const recipeKeys = [...keys, ...sizeKeys, ...offsetKeys];
const measureKeys = [...recipeKeys, "station", ...feedKeys];
const recipeWidth = recipeKeys.length + 2;
const measureWidth = measureKeys.length * 3 + 2;
const header = "ProcessMeasure::" + kind + " { " + names.join(", ") + ", motor_size, motor_offset, station, feed }";
const recipeHeader = "MeasureRecipe::" + kind + " { " + names.join(", ") + ", motor_size, motor_offset }";
const indexes = name => [0, 1, 2].map(index => name + "[" + index + "]");
const size = indexes("motor_size");
const offsets = indexes("motor_offset");
const scalarPatterns = [...names.map(field => "*" + field), ...size, ...offsets, "*station", "feed[0]", "feed[1]"];
const planned = [];
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(path, action) {
    const before = await Bun.file(path).text();
    planned.push([path, before, action(before)]);
}
function insert(before, anchor, text) {
    const index = before.indexOf(anchor);
    assert(index >= 0, anchor);
    return before.slice(0, index) + text + before.slice(index);
}
const rustMap = (fields, value) => fields.map((field, index) => snake(field) + ": " + value(field, index)).join(", ");
const parsed = (value, start, count) => "[" + Array.from({length: count}, (_, index) => value(start + index)).join(", ") + "]";

await edit(root + "🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs", before => {
    const noPose = " | ProcessMeasure::TableRip { .. } => None,";
    assert.equal(before.split(noPose).length, 3);
    let source = before.replaceAll(noPose, " | ProcessMeasure::TableRip { .. } | ProcessMeasure::" + kind + " { .. } => None,");
    source = insert(source, "        ProcessMeasure::ChainBarCrosscut {", "        " + header + " => {\n"
        + "            for (key, value) in [" + measureKeys.map((key, index) => '("' + key + '", ' + scalarPatterns[index] + ")").join(", ") + "] {\n"
        + "                params.push(FlowParam { key: key.into(), value: value.to_string() });\n"
        + "            }\n        }\n");
    const positive = field => 'required_positive("' + field + '")?';
    const finite = field => 'required_finite("' + field + '")?';
    return insert(source, '        "chainBarCrosscut" =>', '        "' + slug + '" => {\n'
        + '            if node.params.iter().any(|p| p.key.starts_with("pose")) { return Err("portable circular crosscut has no pose".into()); }\n'
        + '            let tilt = required_finite("tilt")?; let start = required_finite("feedStart")?; let end = required_finite("feedEnd")?;\n'
        + '            if !(0.0..=std::f64::consts::FRAC_PI_4).contains(&tilt) || start >= end { return Err("invalid circular saw bevel or feed".into()); }\n'
        + "            ProcessMeasure::" + kind + " { " + rustMap(keys, field => field === "tilt" ? "tilt" : positive(field))
        + ", motor_size: [" + sizeKeys.map(positive).join(", ") + "], motor_offset: [" + offsetKeys.map(finite).join(", ")
        + '], station: required_finite("station")?, feed: [start, end] }\n        }\n');
});
await edit(sqlite + "🗄️.sql", before => before
    + "CREATE TABLE process3_measure_circular_crosscut (id INTEGER PRIMARY KEY, measure_id INTEGER NOT NULL REFERENCES process3_measure(id), "
    + measureKeys.map(column => snake(column) + " REAL").join(", ") + ", "
    + measureKeys.map(column => snake(column) + "_ieee754_bits INTEGER NOT NULL, " + snake(column) + "_numeric_class TEXT NOT NULL").join(", ") + ");\n"
    + "CREATE TABLE process3_recipe_circular_crosscut (id INTEGER PRIMARY KEY, capability_id INTEGER NOT NULL REFERENCES process3_capability(id), "
    + recipeKeys.map(column => snake(column) + " TEXT NOT NULL").join(", ") + ");\n");

await edit(sqlite + "🦀️.rs", before => {
    const lines = before.split("\n");
    const last = lines.find(line => line.includes('("process3_recipe_table_rip",'));
    let source = patch(before, last, last + '\n    ("process3_measure_circular_crosscut", ' + measureWidth
        + '),\n    ("process3_recipe_circular_crosscut", ' + recipeWidth + "),");
    source = insert(source, "const CHAIN_BAR: [FloatColumn; 16]", "const CIRCULAR_CROSSCUT: [FloatColumn; " + measureKeys.length + "] = ["
        + measureKeys.map((_, index) => "FloatColumn::Binary64(" + (index + 2) + ")").join(", ") + "];\n");
    source = patch(source, "        73 => &CHAIN_BAR,", "        73 => &CHAIN_BAR,\n        " + measureTable + " => &CIRCULAR_CROSSCUT,");
    source = patch(source, '        MeasureRecipe::ChainBarCrosscut { .. } => "chainBarCrosscut",',
        '        MeasureRecipe::ChainBarCrosscut { .. } => "chainBarCrosscut",\n        MeasureRecipe::' + kind + ' { .. } => "' + slug + '",');
    source = insert(source, "        MeasureRecipe::ChainBarCrosscut {family,", "        " + recipeHeader + " => {\n"
        + "            put(out, " + recipeTable + ", &[Cell::Integer(owner), " + [
            ...names.map(name => "Cell::Text(" + name + ")"), ...[...size, ...offsets].map(name => "Cell::Text(&" + name + ")"),
        ].join(", ") + "])?;\n        }\n");
    source = insert(source, "            ProcessMeasure::ChainBarCrosscut {family,", "            " + header + " => {\n"
        + "                put(&mut out, " + measureTable + ", &[Cell::Integer(measure), "
        + scalarPatterns.map(name => "Cell::Real(" + name + ")").join(", ") + "])?;\n            }\n");
    const text = column => "text(row, " + (column + 2) + ", c)?";
    source = insert(source, '        "chainBarCrosscut" =>', '        "' + slug + '" => {\n'
        + "            let row = rows.one(" + recipeTable + ", parent, c)?;\n"
        + "            MeasureRecipe::" + kind + " { " + rustMap(keys, (_, index) => text(index)) + ", motor_size: "
        + parsed(text, keys.length, 3) + ", motor_offset: " + parsed(text, keys.length + 3, 3) + " }\n        }\n");
    const exact = column => "scalar(row, " + (column + 2) + ", &CIRCULAR_CROSSCUT, c)?";
    const decoder = source.split("\n").find(line => line.trimStart().startsWith("let measure = if measure.text(2)?"));
    return patch(source, decoder, '        let measure = if measure.text(2)?=="' + slug + '" {\n'
        + '            if !rows.children(28, measure.rowid, false, c)?.is_empty() { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "circular crosscut has no pose")); }\n'
        + "            let row = rows.one(" + measureTable + ", measure.rowid, c)?;\n"
        + "            ProcessMeasure::" + kind + " { " + rustMap(keys, (_, index) => exact(index)) + ", motor_size: "
        + parsed(exact, keys.length, 3) + ", motor_offset: " + parsed(exact, keys.length + 3, 3)
        + ", station: " + exact(recipeKeys.length) + ", feed: " + parsed(exact, recipeKeys.length + 1, 2) + " }\n"
        + decoder.replace("let measure = if", "} else if"));
});

await edit(sqlite + "🟦️.ts", before => {
    let source = patch(before, '"process3_recipe_table_rip"]as const',
        '"process3_recipe_table_rip","process3_measure_circular_crosscut","process3_recipe_circular_crosscut"]as const');
    const widths = source.split("\n").find(line => line.startsWith("const widths="));
    source = patch(source, widths, widths.slice(0, -2) + "," + measureWidth + "," + recipeWidth + "];");
    const float = "73:Array.from({length:16},(_,i)=>({index:i+3,width:64 as const}))";
    source = patch(source, float, float + "," + measureTable + ":Array.from({length:" + measureKeys.length + "},(_,i)=>({index:i+2,width:64 as const}))");
    source = insert(source, 'case"chainBarCrosscut":await put(74,', 'case"' + slug + '":await put(' + recipeTable
        + ",[id," + keys.map(field => "v." + field).join(",") + ",...v.motorSize,...v.motorOffset]);break;");
    source = patch(source, '&&step.measure.measure!=="tableRip")await poseRow',
        '&&step.measure.measure!=="tableRip"&&step.measure.measure!=="' + slug + '")await poseRow');
    source = insert(source, 'case"chainBarCrosscut":await put(73,', 'case"' + slug + '":await put(' + measureTable + ",[measure,"
        + keys.map(field => "bits(step.measure." + field + ")").join(",")
        + ",...step.measure.motorSize.map(bits),...step.measure.motorOffset.map(bits),bits(step.measure.station),...step.measure.feed.map(bits)]);break;");
    const values = get => keys.map((field, index) => field + ":" + get(index + 2)).join(",");
    const body = get => "motorSize:" + parsed(get, keys.length + 2, 3) + ",motorOffset:" + parsed(get, keys.length + 5, 3);
    const text = column => "t(r," + column + ")";
    source = insert(source, 'case"chainBarCrosscut":{const r=this.one(74,id)!', 'case"' + slug + '":{const r=this.one('
        + recipeTable + ",id)!;return{recipe," + values(text) + "," + body(text) + "}}");
    const floatAt = column => "f(r," + column + "," + measureTable + ")";
    return insert(source, 'if(t(m,2)==="chainBarCrosscut"){', 'if(t(m,2)==="' + slug + '"){'
        + 'if(rows.one(28,m.rowid,false))throw Error("circular crosscut has no pose");const r=rows.one(' + measureTable
        + ',m.rowid)!,enabled=i(step,6);if(enabled!==0n&&enabled!==1n)throw Error("Process3d boolean differs");'
        + 'stepPayloads.push({id:t(step,3),label:t(step,4),input:t(step,5),enabled:enabled===1n,origin:origin?{machineId:t(origin,2),capabilityId:t(origin,3)}:undefined,measure:{measure:"'
        + slug + '",' + values(floatAt) + "," + body(floatAt) + ",station:" + floatAt(recipeKeys.length + 2)
        + ",feed:" + parsed(floatAt, recipeKeys.length + 3, 2) + "}});continue}");
});

await edit(sqlite + "🧮️semantic/🦀️.rs", before => {
    let source = insert(before, "MeasureRecipe::ChainBarCrosscut{family", recipeHeader + "=>s.texts(["
        + [...names, ...size, ...offsets].map(name => name + ".as_str()").join(",") + "])?,");
    source = insert(source, "ProcessMeasure::ChainBarCrosscut{family", header + "=>{s.add(" + measureKeys.length * 8 + ")?;for value in ["
        + scalarPatterns.join(",") + "]{s.float(value)?;}},");
    source = insert(source, '"chain-bar-crosscut"=>("chainBarCrosscut",0),', '"circular-crosscut"=>("' + slug + '",0),');
    source = insert(source, 'if tag=="chain-bar-crosscut"{', 'if tag=="circular-crosscut"{for id in 0..' + keys.length
        + '{texts(&mut s,recipe,&[id])?;}for id in ' + keys.length + '..' + (keys.length + 2)
        + '{let F::Tuple(v)=field(recipe,id)? else{return Err(invalid())};if v.len()!=3{return Err(invalid())}for value in v{s.text(text(value)?)?;}}}');
    source = insert(source, '"chain-bar-crosscut"=>"chainBarCrosscut",', '"circular-crosscut"=>"' + slug + '",');
    return insert(source, '"chain-bar-crosscut"=>{let family=', '"circular-crosscut"=>{s.add(' + measureKeys.length * 8
        + ')?;for id in 0..' + keys.length + '{float(&mut s,field(m,id)?)?;}for(id,n)in[(' + keys.length
        + ',3),(' + (keys.length + 1) + ',3),(' + (keys.length + 3) + ',2)]{let F::Tuple(v)=field(m,id)? else{return Err(invalid())};if v.len()!=n{return Err(invalid())}for value in v{float(&mut s,value)?;}}float(&mut s,field(m,'
        + (keys.length + 2) + ')?)?;},');
});

const tests = sqlite + "🧪️tests/";
await edit(tests + "🧫️fixtures/🔣️.json", before => {
    const line = before.split("\n").find(value => value.includes('"process3_recipe_table_rip"'));
    return patch(before, line, line + ',\n    "process3_measure_circular_crosscut": ' + measureWidth
        + ',\n    "process3_recipe_circular_crosscut": ' + recipeWidth);
});
await edit(tests + "🧫️fixtures/🚦️public/🔣️.json", before => patch(before, '"domainTables": 81', '"domainTables": 83'));
await edit(tests + "🚦️public/🟦️.ts", before => patch(before, '"domainTables":81', '"domainTables":83'));
await edit(tests + "🦀️.rs", before => patch(before, "assert_eq!(database.tables.len(), 81);", "assert_eq!(database.tables.len(), 83);"));
await edit(tests + "🟦️.ts", before => before + `
test("Process3d SQLite round-trips the portable saw bevel and signed motor offsets", async () => {
    const word = (value: number) => {
        const view = new DataView(new ArrayBuffer(8));
        view.setFloat64(0, value);
        return {bits: view.getBigUint64(0)};
    };
    const expected = full("0000000000000000");
    expected.workshop.machines[0]!.capabilities[0]!.recipe = {
        recipe: "${slug}", ${keys.map(field => field + ': "' + field + '"').join(", ")},
        motorSize: ${JSON.stringify(sizeKeys)}, motorOffset: ${JSON.stringify(offsetKeys)},
    };
    expected.stepPayloads.push({id: "circular", input: "stock", label: "Saw", enabled: true, origin: undefined, measure: {
        measure: "${slug}", ${keys.map(field => field + ": word(" + settings[field] + ")").join(", ")},
        motorSize: [${settings.motorSize.map(value => "word(" + value + ")").join(", ")}],
        motorOffset: [${settings.motorOffset.map(value => "word(" + value + ")").join(", ")}],
        station: word(${fixture.cases[0].station}), feed: [${fixture.cases[0].feed.map(value => "word(" + value + ")").join(", ")}],
    }});
    const database = await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);
    expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
    const sqlite = Database.deserialize(await exportSqliteDatabase(database), {safeIntegers: true});
    expect(sqlite.query("SELECT motor_offset_x_ieee754_bits FROM process3_measure_circular_crosscut").get()).toEqual({
        motor_offset_x_ieee754_bits: BigInt.asIntN(64, word(${settings.motorOffset[0]}).bits),
    });
    expect(sqlite.query("SELECT count(*) AS n FROM process3_measure_pose WHERE measure_id=(SELECT id FROM process3_measure WHERE variant=?)").get("${slug}")).toEqual({n: 0n});
    expect(sqlite.query("PRAGMA foreign_key_check").all()).toEqual([]);
    sqlite.close();
});
`);

assert(!Bun.argv.includes("--apply"));
console.log("Verified portable circular-saw archive projection and regression stages across " + planned.length + " paths");
export { planned as plannedEdits };

