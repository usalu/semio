/** 📏 Compares exact Rust DXF writer turns and section order against independent SQLite counts. */
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Parser from "web-tree-sitter";
import { Database } from "bun:sqlite";

const ticket = import.meta.dir, generated = join(ticket, "🗑️generated");
const [before] = process.argv.slice(2);
const vector = JSON.parse(readFileSync(join(ticket, "bim-flat-r12-table-turns.json"), "utf8"));
const [row] = JSON.parse(readFileSync(join(ticket, before ? "bim-flat-r12-writer-fragment-0824.json" : "bim-flat-r12-table-turns-fragment-1618.json"), "utf8"));
const source = readFileSync(join(generated, "sheet-objects", row.after), "utf8");
assert.equal(Bun.SHA256.hash(source, "hex"), row.after);
const dependency = join(process.cwd(), "node_modules");
await Parser.init({ locateFile: () => join(dependency, "web-tree-sitter/tree-sitter.wasm") });
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(join(dependency, "tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const tree = parser.parse(source), root = tree.rootNode;
assert.equal(root.hasError(), false);
const item = (kind, name, field = "name") => {
  const match = root.descendantsOfType(kind).find(node => node.childForFieldName(field)?.text === name);
  assert.ok(match, name);
  return match.text;
};
const helpers = ["push_tag","print_unknown","print_record","print_polyline_start","print_polyline_vertex","print_dxf_document",
  "print_header_section","print_table_block","print_linetype","print_layer","print_style","print_tables_section",
  ...(before ? [] : ["print_header_var", "print_table_start"])].map(name => item("function_item",name)).join("\n");
const stub = `
#[derive(Default)]
struct DxfSnapshot { header_vars:Vec<DxfHeaderVar>,tables:DxfTables,other_tables:Vec<DxfOtherTable>,blocks:Vec<Block>,entities:Vec<DxfEntity> }
struct Block { entities:Vec<DxfEntity> }
#[derive(Clone)]
enum DxfValue { Str{value:String},Int{value:i64},Double{value:f64} }
#[derive(Clone)]
struct DxfHeaderVar {name:String,group_code:i32,value:DxfValue,extra_group_codes:Vec<(i32,DxfValue)>}
struct DxfPolyline {vertices:Vec<DxfVertex>,closed:bool,layer:String,unknown_group_codes:Vec<(i32,DxfValue)>}
#[derive(Default)]
struct DxfVertex {x:f64,y:f64,z:f64,bulge:f64,unknown_group_codes:Vec<(i32,DxfValue)>}
struct DxfText {position:[f64;3],height:f64,value:String,layer:String,unknown_group_codes:Vec<(i32,DxfValue)>}
#[derive(Default)]
struct DxfTables { linetypes:Vec<DxfLinetype>, layers:Vec<DxfLayer>, styles:Vec<DxfStyle> }
struct DxfLinetype { name:String,flags:i16,description:String,unknown_group_codes:Vec<(i32,DxfValue)> }
struct DxfLayer { name:String,flags:i16,color:i16,linetype:String,unknown_group_codes:Vec<(i32,DxfValue)> }
struct DxfStyle { name:String,flags:i16,font_name:String,unknown_group_codes:Vec<(i32,DxfValue)> }
struct DxfTag { code:i32,value:String }
struct DxfOtherTable { name:String,tags:Vec<DxfTag> }
enum DxfEntity {Polyline(DxfPolyline),Text(DxfText),Modern}
fn needs_r2000(entity:&DxfEntity)->bool {matches!(entity,DxfEntity::Modern)}
mod modern_entities {
    use super::*;
    pub fn version(header:&[DxfHeaderVar])->Option<&str> {
        header.iter().find(|var|var.name=="$ACADVER").and_then(|v|match &v.value{DxfValue::Str{value}=>Some(value.as_str()),_=>None})
    }
    pub fn number(value:&DxfValue)->f64 {if let DxfValue::Int{value}=value {*value as f64} else {0.0}}
}
fn split_record(_: &[(i32,DxfValue)])->[Vec<(i32,DxfValue)>;4] {Default::default()}
fn format_dxf_value(value:&DxfValue)->String {match value {DxfValue::Str{value}=>value.clone(),DxfValue::Int{value}=>value.to_string(),DxfValue::Double{value}=>value.to_string()}}
fn header_var_value_pairs(code:i32,value:&DxfValue)->Vec<(i32,String)>{vec![(code,format_dxf_value(value))]}
fn encode_characters(text:&str)->String {
    let mut out=String::new();
    for c in text.chars(){ if c.is_ascii(){out.push(c)} else {
        for unit in c.encode_utf16(&mut [0u16;2]){out.push_str(&format!(r"\\U+{unit:04X}"))}
    }}
    out
}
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
const main = `
fn main() {
    let mut header_vars=vec![DxfHeaderVar{name:"$ACADVER".into(),group_code:1,value:DxfValue::Str{value:"AC1009".into()},extra_group_codes:vec![]}];
    header_vars.extend((0..${vector.variables}).map(|i| DxfHeaderVar{name:format!("$TEST{i}"),group_code:70,value:DxfValue::Int{value:i},extra_group_codes:vec![]}));
    let tables=DxfTables{
        linetypes:(0..${vector.linetypes}).map(|i| DxfLinetype{name:format!("DASH_{i}"),flags:0,description:"Stil für Plan".into(),unknown_group_codes:vec![]}).collect(),
        layers:(0..${vector.layers}).map(|i| DxfLayer{name:format!("L_{i}"),flags:0,color:7,linetype:"DASH_1".into(),unknown_group_codes:vec![]}).collect(),
        styles:(0..${vector.styles}).map(|i| DxfStyle{name:format!("STYLE_{i}"),flags:0,font_name:"txt".into(),unknown_group_codes:vec![]}).collect(),
    };
    let other_tables=vec![DxfOtherTable{name:"CUSTOM".into(),tags:(0..${vector.auxTags}).map(|i| DxfTag{code:999,value:format!("RAW_{i}")}).collect()}];
    let path=DxfEntity::Polyline(DxfPolyline{vertices:(0..${vector.vertices}).map(|x|DxfVertex{x:f64::from(x),..Default::default()}).collect(),closed:false,layer:"L_0".into(),unknown_group_codes:vec![]});
    let caption=DxfEntity::Text(DxfText{position:[0.0;3],height:3.0,value:${JSON.stringify(vector.caption)}.into(),layer:"L_0".into(),unknown_group_codes:vec![]});
    let snapshot=DxfSnapshot{header_vars,tables,other_tables,entities:vec![path,caption],..Default::default()};
    let canonical=print_dxf_document(&snapshot);
    let mut writer=FlatR12Writer::new(snapshot).unwrap();
    let mut ends=vec![0];
    loop {
        let finished=writer.advance(${vector.budget}).unwrap();
        ends.push(writer.text.as_ref().unwrap().lines().count()/2);
        if finished {break;}
        assert!(writer.take_text().is_none());
    }
    assert_eq!(writer.take_text().as_deref(),Some(canonical.as_str()));
    println!("{:?}",ends);
    print!("{}",canonical);
}
`;
const scratch = mkdtempSync(join(generated,"flat-table-"));
try {
  const rust = join(scratch,"main.rs"), binary=join(scratch, process.platform === "win32" ? "gate.exe" : "gate");
  const phase = before ? "" : "#[derive(Clone,Copy,PartialEq,Eq)]\n"+item("enum_item","FlatR12Phase");
  writeFileSync(rust,stub+helpers+phase+item("struct_item","FlatR12Writer")+item("impl_item","FlatR12Writer","type")+main);
  const compiled=Bun.spawnSync(["rustc","--edition=2024","-Awarnings",rust,"-o",binary]);
  assert.equal(compiled.exitCode,0,compiled.stderr.toString());
  const run=Bun.spawnSync([binary]);
  assert.equal(run.exitCode,0,run.stderr.toString());
  const [offsets,...lines]=run.stdout.toString().trimEnd().split("\n");
  const turns=JSON.parse(offsets), tags=[];
  for(let i=0;i<lines.length;i+=2)tags.push({id:i/2,code:Number(lines[i]),value:lines[i+1]});
  using db=new Database(":memory:");
  db.exec("create table tag (id integer primary key, code integer, value text)");
  const insert=db.query("insert into tag values (?,?,?)");
  db.transaction(()=>tags.forEach(({id,code,value})=>insert.run(id,code,value)))();
  const values=(code,value)=>db.query("select count(*) as n from tag where code=? and value like ?").get(code,value).n;
  assert.equal(values(9,"$TEST%"),vector.variables);
  assert.equal(values(0,"LTYPE"),vector.linetypes);
  assert.equal(values(0,"LAYER"),vector.layers);
  assert.equal(values(0,"STYLE"),vector.styles);
  assert.equal(values(999,"RAW_%"),vector.auxTags);
  assert.equal(values(0,"VERTEX"),vector.vertices);
  assert.deepEqual(db.query("select b.value from tag a join tag b on b.id=a.id+1 where a.code=0 and a.value='SECTION' order by a.id").all().map(row=>row.value),["HEADER","TABLES","BLOCKS","ENTITIES"]);
  assert.ok(turns.length>Math.ceil((vector.variables+vector.linetypes+vector.layers+vector.styles+vector.auxTags+vector.vertices)/vector.budget));
  const tableRecordCount=db.query("select count(*) as n from tag where id>=? and id<? and ((code=0 and value in ('LTYPE','LAYER','STYLE')) or code=9 or code=999)");
  assert.ok(turns.slice(1).every((end,index)=>tableRecordCount.get(turns[index],end).n<=vector.budget),"A turn exceeded the record budget");
  console.log("DXF tables and entities resume in canonical order, with the expected record counts and per-turn limit");
} finally {
  rmSync(scratch,{recursive:true,force:true});
  tree.delete();
}
