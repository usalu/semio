import { readFile, writeFile } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/";
const edits = new Map();
async function replace(path, before, after) {
  const text = edits.has(path) ? edits.get(path) : await readFile(path, "utf8");
  if (!text.includes(before) || text.indexOf(before) !== text.lastIndexOf(before)) throw Error(`anchor differs: ${path}`);
  edits.set(path, text.replace(before, after));
}
const rust = root + "🦀️.rs";
let source = await readFile(rust, "utf8");
const table = source.match(/const TABLES: \[\(&str, usize\); (\d+)\] = \[([\s\S]*?)\n\];/);
if (!table || Number(table[1]) !== 46) throw Error("expected countersink ordinal 46");
source = source.replace(table[0], `const TABLES: [(&str, usize); 47] = [${table[2]}\n    ("process3_measure_countersink", 11),\n];`);
edits.set(rust, source);
await replace(rust, '        5 | 37 | 42 => &THREE,', '        5 | 37 | 42 | 46 => &THREE,');
await replace(rust, '            ProcessMeasure::Drill { radius, depth, .. } => {\n                put(&mut out, 26,', '            ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } => {\n                put(&mut out, 46, &[Cell::Integer(measure), Cell::Real(*bore_radius), Cell::Real(*top_radius), Cell::Real(*depth)])?;\n            }\n            ProcessMeasure::Drill { radius, depth, .. } => {\n                put(&mut out, 26,');
await replace(rust, '            "drill" => {\n                let row = rows.one(26, measure.rowid, c)?;', '            "countersink" => {\n                let row = rows.one(46, measure.rowid, c)?;\n                ProcessMeasure::Countersink { bore_radius: scalar(row, 2, &THREE, c)?, top_radius: scalar(row, 3, &THREE, c)?, depth: scalar(row, 4, &THREE, c)?, pose }\n            }\n            "drill" => {\n                let row = rows.one(26, measure.rowid, c)?;');
const sqlPath = root + "🗄️.sql";
const sql = await readFile(sqlPath, "utf8");
edits.set(sqlPath, sql + '\nCREATE TABLE process3_measure_countersink (id INTEGER PRIMARY KEY, measure_id INTEGER NOT NULL REFERENCES process3_measure(id), bore_radius REAL, top_radius REAL, depth REAL, bore_radius_ieee754_bits INTEGER NOT NULL, bore_radius_numeric_class TEXT NOT NULL, top_radius_ieee754_bits INTEGER NOT NULL, top_radius_numeric_class TEXT NOT NULL, depth_ieee754_bits INTEGER NOT NULL, depth_numeric_class TEXT NOT NULL);\n');
const semantic = root + "🧮️semantic/🦀️.rs";
await replace(semantic, 'ProcessMeasure::Drill{radius,depth,..}=>{s.add(16)?;s.float(*radius)?;s.float(*depth)?;}', 'ProcessMeasure::Drill{radius,depth,..}=>{s.add(16)?;s.float(*radius)?;s.float(*depth)?;},ProcessMeasure::Countersink{bore_radius,top_radius,depth,..}=>{s.add(16)?;s.float(*bore_radius)?;s.float(*top_radius)?;s.float(*depth)?;}');
await replace(semantic, '"drill"=>{pose(&mut s,record(field(m,2)?)?)?;s.add(16)?;float(&mut s,field(m,0)?)?;float(&mut s,field(m,1)?)?;}', '"drill"=>{pose(&mut s,record(field(m,2)?)?)?;s.add(16)?;float(&mut s,field(m,0)?)?;float(&mut s,field(m,1)?)?;},"countersink"=>{pose(&mut s,record(field(m,3)?)?)?;s.add(16)?;for id in 0..3{float(&mut s,field(m,id)?)?;}}');
const ts = root + "🟦️.ts";
const current = await readFile(ts, "utf8");
const tables = current.match(/const tables=\[([^\]]+)\]as const;/);
const widths = current.match(/const widths=\[([^\]]+)\];/);
if (!tables || !widths || tables[1].split(",").length !== 46 || widths[1].split(",").length !== 46) throw Error("expected 46 TypeScript tables");
edits.set(ts, current.replace(tables[0], `const tables=[${tables[1]},"process3_measure_countersink"]as const;`).replace(widths[0], `const widths=[${widths[1]},11];`));
await replace(ts, '};\nfunction bits(v:Binary64)', ',46:[{index:2,width:64},{index:3,width:64},{index:4,width:64}]};\nfunction bits(v:Binary64)');
await replace(ts, 'case"routedPass":{const route=await put(40,', 'case"countersink":await put(46,[measure,bits(step.measure.boreRadius),bits(step.measure.topRadius),bits(step.measure.depth)]);break;case"routedPass":{const route=await put(40,');
await replace(ts, 'case"routedPass":{const r=rows.one(40,m.rowid)!,points=', 'case"countersink":{const r=rows.one(46,m.rowid)!;measure={measure:"countersink",boreRadius:f(r,2,46),topRadius:f(r,3,46),depth:f(r,4,46),pose:p};break}case"routedPass":{const r=rows.one(40,m.rowid)!,points=');
const testPath = root + "🧪️tests/🦀️.rs";
await replace(testPath, '            ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } => {\n                for value in [duration_seconds, blanket_width, blanket_depth] { assert_eq!(value.to_bits(), w); }\n            }', '            ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } => {\n                for value in [duration_seconds, blanket_width, blanket_depth] { assert_eq!(value.to_bits(), w); }\n            }\n            ProcessMeasure::Countersink { bore_radius, top_radius, depth, .. } => {\n                for value in [bore_radius, top_radius, depth] { assert_eq!(value.to_bits(), w); }\n            }');
await replace(testPath, '#[test]\nfn sqlite_snapshot_process3d_tool_change_native_formats_round_trip()', `#[test]
fn sqlite_snapshot_process3d_countersink_native_formats_round_trip() {
    for word in words() {
        let mut expected = full(word);
        let f = f64::from_bits(word);
        expected.step_payloads.push(ProcessStep { id: "countersink".into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::Countersink { bore_radius: f, top_radius: f, depth: f, pose: pose(f) } });
        let text = Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();
        assert_full(&text, &expected, word);
        let binary = Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();
        assert_full(&binary, &expected, word);
    }
}
#[test]
fn sqlite_snapshot_process3d_tool_change_native_formats_round_trip()`);
const fixturePath = root + "🧪️tests/🧫️fixtures/🔣️.json";
const fixture = JSON.parse(await readFile(fixturePath, "utf8"));
fixture.tableWidths.process3_measure_countersink = 11;
fixture.measureVariants.push("countersink");
edits.set(fixturePath, JSON.stringify(fixture, null, 2) + "\n");
const tsTest = root + "🧪️tests/🟦️.ts";
let tsTestSource = await readFile(tsTest, "utf8");
tsTestSource += `\ntest("Process3d SQLite round-trips durable countersink words",async()=>{const expected=full("3fe0000000000000");const pose=expected.stockPayload.pose;const word={bits:0x3fe0000000000000n};expected.stepPayloads.push({id:"countersink",input:expected.stockId,label:"Countersink",enabled:true,measure:{measure:"countersink",boreRadius:word,topRadius:word,depth:word,pose}});const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected)});\n`;
edits.set(tsTest, tsTestSource);
const publicFixture = root + "🧪️tests/🧫️fixtures/🚦️public/🔣️.json";
await replace(publicFixture, '"domainTables": 46', '"domainTables": 47');
const publicTest = root + "🧪️tests/🚦️public/🟦️.ts";
await replace(publicTest, '"domainTables":46', '"domainTables":47');
for (const [path, text] of edits) await writeFile(path, text);
