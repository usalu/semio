import assert from "node:assert/strict";
import { Database } from "bun:sqlite";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/";
const read = path => globalThis.wallSawPrefix?.get(path) ?? Bun.file(path).text();
const paths = ["🗄️.sql", "🟦️.ts", "🦀️.rs"].map(file => root + file);
const [beforeSql, beforeTs, beforeRust] = await Promise.all(paths.map(read));
const fixture = await Bun.file(new URL("./wall-saw-panel.json", import.meta.url)).json();
const input = fixture.cases[0];
const settings = Object.keys(input.tool);
const snake = field => field.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
const groups=[["feed",2],["rail",2],["anchors",2],["leftSupportMin",3],["leftSupportMax",3],["rightSupportMin",3],["rightSupportMax",3]];
const coordinates = [{name:"front",ts:"front",rust:"front"},{name:"station",ts:"station",rust:"station"},...groups.flatMap(([key,n])=>Array.from({length:n},(_,i)=>({name:snake(key)+"_"+i,ts:key+"["+i+"]",rust:snake(key)+"["+i+"]"})))];
const parameters = settings.map(key => ({name: snake(key), ts: key, rust: snake(key)}));
const fields = [...parameters, ...coordinates];
const suffix = "wall_saw_panel";
const slug = "wallSawPanel";
const kind = "WallSawPanel";
const measureName = "process3_measure_" + suffix;
const recipeName = "process3_recipe_" + suffix;
const floats = "WALL_SAW_PANEL";
const db = new Database(":memory:", {safeIntegers: true});
db.exec(beforeSql);
const tables = db.query("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY rowid").all();
const measure = tables.length;
const recipe = measure + 1;
const last = tables.at(-1).name;
assert([89,91,93].includes(measure), "Expected mounted planers and at most the two ordered predecessors.");
const width = fields.length * 3 + 2;
const recipeWidth = parameters.length + 2;
const sql = beforeSql + "CREATE TABLE " + measureName + " (id INTEGER PRIMARY KEY, measure_id INTEGER NOT NULL REFERENCES process3_measure(id), "
    + fields.map(field => field.name + " REAL").join(", ") + ", "
    + fields.map(field => field.name + "_ieee754_bits INTEGER NOT NULL, " + field.name + "_numeric_class TEXT NOT NULL").join(", ")
    + ");\nCREATE TABLE " + recipeName + " (id INTEGER PRIMARY KEY, capability_id INTEGER NOT NULL REFERENCES process3_capability(id), "
    + parameters.map(field => field.name + " TEXT NOT NULL").join(", ") + ");\n";
db.exec(sql.slice(beforeSql.length));
assert.equal(db.query("SELECT * FROM pragma_table_info(?)").all(measureName).length, width);
assert.equal(db.query("SELECT * FROM pragma_table_info(?)").all(recipeName).length, recipeWidth);
const values = [...Object.values(input.tool), input.front,input.station,...input.feed,...input.rail,...input.anchors,...input.supports.flat(2)];
const words = values.map(value => {
    const view = new DataView(new ArrayBuffer(8));
    view.setFloat64(0, value);
    return view.getBigInt64(0);
});
db.query("INSERT INTO " + measureName + " VALUES (" + Array(width).fill("?").join(",") + ")")
    .run(1, 1, ...values, ...words.flatMap(word => [word, "finite"]));
const selected = db.query("SELECT * FROM " + measureName).get();
fields.forEach((field, index) => {
    assert.equal(selected[field.name], values[index]);
    assert.equal(selected[field.name + "_ieee754_bits"], words[index]);
});
db.close();

function replace(source, anchor, after) {
    assert(anchor && source.split(anchor).length === 2, anchor);
    return source.replace(anchor, () => after);
}

let ts = replace(beforeTs, '"' + last + '"]as const', '"' + last + '","' + measureName + '","' + recipeName + '"]as const');
const widths = ts.match(/const widths=\[([^\]]+)\]/);
assert(widths && widths[1].split(",").length === measure);
ts = replace(ts, widths[0], "const widths=[" + widths[1] + "," + width + "," + recipeWidth + "]");
const columns = ts.split("\n").find(line => line.startsWith("const columns:"));
ts = replace(ts, columns, columns.slice(0, -2) + "," + measure
    + ":Array.from({length:" + fields.length + "},(_,i)=>({index:i+2,width:64 as const}))};");
const ordinalRecipe = 'case"slidingMiter":await put(84,';
ts = replace(ts, ordinalRecipe, 'case"' + slug + '":await put(' + recipe + ',[id,'
    + parameters.map(field => "v." + field.ts).join(",") + ']);break;' + ordinalRecipe);
const noPose = '&&step.measure.measure!=="slidingMiter"';
ts = replace(ts, noPose, noPose + '&&step.measure.measure!=="' + slug + '"');
const ordinalMeasure = 'case"slidingMiter":await put(83,';
ts = replace(ts, ordinalMeasure, 'case"' + slug + '":await put(' + measure + ',[measure,'
    + fields.map(field => "bits(step.measure." + field.ts + ")").join(",") + ']);break;' + ordinalMeasure);
const readRecipe = 'case"slidingMiter":{const r=this.one(84,id)!';
ts = replace(ts, readRecipe, 'case"' + slug + '":{const r=this.one(' + recipe + ',id)!;return{recipe,'
    + parameters.map((field, index) => field.ts + ":t(r," + (index + 2) + ")").join(",") + '}}' + readRecipe);
const tsField = index => "f(r," + (index + 2) + "," + measure + ")";
let offset=parameters.length; const fromTs = parameters.map((field,index)=>field.ts+":"+tsField(index)).concat(["front:"+tsField(offset++),"station:"+tsField(offset++),...groups.map(([k,n])=>k+":["+Array.from({length:n},()=>tsField(offset++)).join(",")+"]")]).join(",");
const readMeasure = 'if(t(m,2)==="slidingMiter"){';
ts = replace(ts, readMeasure, 'if(t(m,2)==="' + slug + '"){if(rows.one(28,m.rowid,false))throw Error("wall saw panel has no pose");const r=rows.one(' + measure + ',m.rowid)!,enabled=i(step,6);if(enabled!==0n&&enabled!==1n)throw Error("Process3d boolean differs");stepPayloads.push({id:t(step,3),label:t(step,4),input:t(step,5),enabled:enabled===1n,origin:origin?{machineId:t(origin,2),capabilityId:t(origin,3)}:undefined,measure:{measure:"' + slug + '",' + fromTs + '}});continue}' + readMeasure);
new Bun.Transpiler({loader: "ts"}).transformSync(ts);

const lastRust = beforeRust.split("\n").find(line => line.includes('("' + last + '",'));
let rust = replace(beforeRust, lastRust, lastRust + '\n    ("' + measureName + '", ' + width
    + '),\n    ("' + recipeName + '", ' + recipeWidth + '),');
const reference = "const SLIDING_MITER: [FloatColumn; 32]";
rust = replace(rust, reference, "const " + floats + ": [FloatColumn; " + fields.length + "] = ["
    + fields.map((_, i) => "FloatColumn::Binary64(" + (i + 2) + ")").join(",") + "];\n" + reference);
rust = replace(rust, "        83 => &SLIDING_MITER,", "        " + measure + " => &" + floats + ",\n        83 => &SLIDING_MITER,");
const variant = '        MeasureRecipe::SlidingMiter { .. } => "slidingMiter",';
rust = replace(rust, variant, '        MeasureRecipe::' + kind + ' { .. } => "' + slug + '",\n' + variant);
const writer = rust.indexOf("fn recipe(out:");
const writerAnchor = rust.indexOf("        MeasureRecipe::SlidingMiter {", writer);
assert(writer >= 0 && writerAnchor > writer);
const bind = parameters.map(field => field.rust).join(",");
rust = rust.slice(0, writerAnchor) + "        MeasureRecipe::" + kind + " {" + bind + "} => {put(out,"
    + recipe + ",&[Cell::Integer(owner)," + parameters.map(field => "Cell::Text(" + field.rust + ")").join(",") + "])?;}\n"
    + rust.slice(writerAnchor);
const emit = "            ProcessMeasure::SlidingMiter {";
const encoded = fields.map(field => "Cell::Real(" + (field.rust.includes("[") ? "" : "*") + field.rust + ")").join(",");
rust = replace(rust, emit, "            ProcessMeasure::" + kind + " {" + bind + ",front,station,"+groups.map(([k])=>snake(k)).join(",")+"} => {put(&mut out,"
    + measure + ",&[Cell::Integer(measure)," + encoded + "])?;}\n" + emit);
const parseRecipe = '        "slidingMiter" =>';
rust = replace(rust, parseRecipe, '        "' + slug + '" => {let row=rows.one(' + recipe + ',parent,c)?;MeasureRecipe::' + kind + " {"
    + parameters.map((field, index) => field.rust + ":text(row," + (index + 2) + ",c)?").join(",") + "}}\n" + parseRecipe);
const readRust = '        } else if measure.text(2)?=="slidingMiter" {';
const scalar = index => "scalar(row," + (index + 2) + ",&" + floats + ",c)?";
offset=parameters.length;const decoded=parameters.map((field,index)=>field.rust+":"+scalar(index)).concat(["front:"+scalar(offset++),"station:"+scalar(offset++),...groups.map(([k,n])=>snake(k)+":["+Array.from({length:n},()=>scalar(offset++)).join(",")+"]")]).join(",");
rust = replace(rust, readRust, '        } else if measure.text(2)?=="' + slug + '" {\n'
    + '            if !rows.children(28,measure.rowid,false,c)?.is_empty(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"wall saw panel has no pose"));}\n'
    + '            let row=rows.one(' + measure + ',measure.rowid,c)?;ProcessMeasure::' + kind + " {" + decoded + "}\n" + readRust);
const formatted = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {stdin: Buffer.from(rust), stdout: "ignore", stderr: "pipe"});
assert.equal(formatted.exitCode, 0, formatted.stderr.toString());
assert(!Bun.argv.includes("--apply"));
export const plannedEdits = [[paths[0], beforeSql, sql], [paths[1], beforeTs, ts], [paths[2], beforeRust, rust]];
console.log("Staged wall saw SQLite and independently checked " + fields.length + " ordinal binary64 words.");
