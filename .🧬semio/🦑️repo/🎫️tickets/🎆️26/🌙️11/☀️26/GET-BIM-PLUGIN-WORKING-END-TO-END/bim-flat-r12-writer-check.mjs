/** 🖋️ Compiles the staged R12 record writer with a small stand-in for the schema and tests output parity. */
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Parser from "web-tree-sitter";
import { Database } from "bun:sqlite";

const ticket = import.meta.dir, generated = join(ticket, "🗑️generated");
const [row] = JSON.parse(readFileSync(join(ticket, "bim-flat-r12-writer-fragment-0824.json"), "utf8"));
const source = readFileSync(join(generated, "sheet-objects", row.after), "utf8");
assert.equal(Bun.SHA256.hash(source, "hex"), row.after);
const dependency = join(process.cwd(), "node_modules");
await Parser.init({ locateFile: () => join(dependency, "web-tree-sitter/tree-sitter.wasm") });
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(join(dependency, "tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const tree = parser.parse(source), root = tree.rootNode;
assert.equal(root.hasError(), false);
const item = (kind, name) => {
  const match = root.descendantsOfType(kind).find(node => node.childForFieldName("name")?.text === name);
  assert.ok(match, name);
  return match.text;
};
const impl = root.descendantsOfType("impl_item").find(node => node.childForFieldName("type")?.text === "FlatR12Writer");
assert.ok(impl);
const helpers = ["push_tag","print_unknown","print_record","print_polyline_start","print_polyline_vertex","print_dxf_document"].map(name => item("function_item",name)).join("\n");
const tests = item("mod_item", "flat_writer_tests");
const stub = `
#[derive(Default)]
struct DxfSnapshot { header_vars:Vec<DxfHeaderVar>,tables:(),other_tables:Vec<()>,blocks:Vec<Block>,entities:Vec<DxfEntity> }
struct Block { entities:Vec<DxfEntity> }
#[derive(Clone)]
enum DxfValue { Str{value:String},Int{value:i64},Double{value:f64} }
#[derive(Clone)]
struct DxfHeaderVar {name:String,group_code:i32,value:DxfValue,extra_group_codes:Vec<(i32,DxfValue)>}
struct DxfPolyline {vertices:Vec<DxfVertex>,closed:bool,layer:String,unknown_group_codes:Vec<(i32,DxfValue)>}
#[derive(Default)]
struct DxfVertex {x:f64,y:f64,z:f64,bulge:f64,unknown_group_codes:Vec<(i32,DxfValue)>}
struct DxfText {position:[f64;3],height:f64,value:String,layer:String,unknown_group_codes:Vec<(i32,DxfValue)>}
enum DxfEntity {Polyline(DxfPolyline),Text(DxfText),Modern}
fn needs_r2000(entity:&DxfEntity)->bool {matches!(entity,DxfEntity::Modern)}
mod modern_entities {
    use super::*;
    pub fn version(header:&[DxfHeaderVar])->Option<&str> {
        header.iter().find(|var|var.name=="$ACADVER").and_then(|v|match &v.value{DxfValue::Str{value}=>Some(value.as_str()),_=>None})
    }
    pub fn number(value:&DxfValue)->f64 {if let DxfValue::Int{value}=value {*value as f64} else {0.0}}
}
fn split_record(_: &[(i32,DxfValue)])->[Vec<(i32,DxfValue)>;4] {unreachable!("no modern records")}
fn format_dxf_value(value:&DxfValue)->String {match value {DxfValue::Str{value}=>value.clone(),DxfValue::Int{value}=>value.to_string(),DxfValue::Double{value}=>value.to_string()}}
fn encode_characters(text:&str)->String {
    let mut out=String::new();
    for c in text.chars(){ if c.is_ascii(){out.push(c)} else {
        for unit in c.encode_utf16(&mut [0u16;2]){out.push_str(&format!(r"\\U+{unit:04X}"))}
    }}
    out
}
fn print_header_section(header:&[DxfHeaderVar],out:&mut String) {
    push_tag(out,0,"SECTION");push_tag(out,2,"HEADER");
    for var in header {push_tag(out,9,&var.name);push_tag(out,var.group_code,&format_dxf_value(&var.value));print_unknown(out,&var.extra_group_codes)}
    push_tag(out,0,"ENDSEC");
}
fn print_tables_section(_: &(), _: &[()], _: bool, out:&mut String){push_tag(out,0,"SECTION");push_tag(out,2,"TABLES");push_tag(out,0,"ENDSEC")}
fn print_blocks_section(_: &[Block], _: bool, out:&mut String){push_tag(out,0,"SECTION");push_tag(out,2,"BLOCKS");push_tag(out,0,"ENDSEC")}
fn print_entity(entity:&DxfEntity,modern:bool,out:&mut String) {
    match entity {
        DxfEntity::Polyline(path) => {
            let solid=print_polyline_start(out,modern,path);
            for vertex in &path.vertices {print_polyline_vertex(out,modern,&path.layer,solid,vertex);}
            push_tag(out,0,"SEQEND");
        }
        DxfEntity::Text(t) => {
            let geometry=[(10,DxfValue::Double{value:t.position[0]}),(40,DxfValue::Double{value:t.height}),(1,DxfValue::Str{value:t.value.clone()})];
            print_record(out,modern,"TEXT",&t.layer,&geometry,&t.unknown_group_codes);
        }
        DxfEntity::Modern=>unreachable!("not a flat R12 entity"),
    }
}
fn print_entities(entities:&[DxfEntity],modern:bool,out:&mut String){for entity in entities {print_entity(entity,modern,out)}}
`;
const extra = `
#[test]
fn rejects_future_entity_without_publishing_a_partial_file() {
    let header_vars=vec![DxfHeaderVar{name:"$ACADVER".into(),group_code:1,value:DxfValue::Str{value:"AC1009".into()},extra_group_codes:vec![]}];
    let mut writer=FlatR12Writer::new(DxfSnapshot{header_vars,entities:vec![DxfEntity::Modern],..Default::default()}).unwrap();
    assert!(writer.advance(8).is_err());
    assert!(writer.take_text().is_none());
}
#[test]
fn prints_real_record_sequence() {
    let header_vars=vec![DxfHeaderVar{name:"$ACADVER".into(),group_code:1,value:DxfValue::Str{value:"AC1009".into()},extra_group_codes:vec![]}];
    let path=DxfEntity::Polyline(DxfPolyline{
        vertices:vec![DxfVertex{x:12.0,y:34.0,bulge:0.25,..Default::default()},DxfVertex{x:56.0,y:78.0,..Default::default()}],
        closed:true,layer:"reference".into(),unknown_group_codes:vec![(6,DxfValue::Str{value:"DASHED".into()})],
    });
    let text=DxfEntity::Text(DxfText{position:[0.0;3],height:3.0,value:"Süd 🧱".into(),layer:"note".into(),unknown_group_codes:vec![]});
    let mut writer=FlatR12Writer::new(DxfSnapshot{header_vars,entities:vec![path,text],..Default::default()}).unwrap();
    while !writer.advance(1).unwrap() {}
    std::fs::write(std::env::var("BIM_TEST_FLAT_R12_OUTPUT").unwrap(),writer.take_text().unwrap()).unwrap();
}
`;
const folder = mkdtempSync(join(generated,"flat-r12-"));
try {
  const input = join(folder,"check.rs"), executable = join(folder, process.platform === "win32" ? "check.exe" : "check"), output = join(folder,"drawing.dxf");
  writeFileSync(input,stub + helpers + item("struct_item","FlatR12Writer") + impl.text + "#[cfg(test)]\n"+tests + extra);
  const compiled = Bun.spawnSync(["rustc","--edition=2024","--test","-Awarnings",input,"-o",executable]);
  assert.equal(compiled.exitCode,0,compiled.stderr.toString());
  const run = Bun.spawnSync([executable],{env:{...process.env,BIM_TEST_FLAT_R12_OUTPUT:output}});
  assert.equal(run.exitCode,0,run.stdout.toString()+"\n"+run.stderr.toString());
  const tokens = readFileSync(output,"utf8").trimEnd().split("\n");
  assert.equal(tokens.length%2,0);
  const tags = [];
  for(let i=0;i<tokens.length;i+=2)tags.push([Number(tokens[i]),tokens[i+1]]);
  const db = new Database(":memory:");
  try {
    const sequence = db.query("SELECT json_extract(value, '$[1]') AS kind FROM json_each(?) WHERE json_extract(value, '$[0]') = 0 ORDER BY key").all(JSON.stringify(tags)).map(row=>row.kind);
    assert.deepEqual(sequence,["SECTION","ENDSEC","SECTION","ENDSEC","SECTION","ENDSEC","SECTION","POLYLINE","VERTEX","VERTEX","SEQEND","TEXT","ENDSEC","EOF"]);
    assert.ok(tags.some(([code,value])=>code===1 && value==="S\\U+00FCd \\U+D83E\\U+DDF1"));
    assert.deepEqual(tags.filter(([code])=>code===42).map(([,value])=>Number(value)),[.25,0]);
  } finally { db.close(); }
  console.log(run.stdout.toString().trim());
  console.log("SQLite confirmed R12 section and vertex order, UTF-16 escapes and bulge values.");
} finally { rmSync(folder,{recursive:true,force:true}); tree.delete(); }
