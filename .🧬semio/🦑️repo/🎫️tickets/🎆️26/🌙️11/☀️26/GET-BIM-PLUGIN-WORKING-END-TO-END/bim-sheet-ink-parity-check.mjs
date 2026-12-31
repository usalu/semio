/** 🖋️ Compiles exact staged sheet ink and layout helpers against neutral mixed-sheet vectors. */
import assert from "node:assert/strict";
import { readFileSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
const here=import.meta.dir,generated=join(here,"🗑️generated"), dependency=join(process.cwd(),"node_modules");
const sha=bytes=>Bun.SHA256.hash(bytes,"hex");
const [row]=JSON.parse(readFileSync(join(here,"bim-sheet-ink-cursor-fragment.json"),"utf8"));
const baseline=readFileSync(join(generated,"sheet-objects",row.after),"utf8");
assert.equal(sha(baseline),row.after);
const bounded=process.argv.includes("--bounded-wrap");
const linear=bounded||process.argv.includes("--linear");
const wrapRows=JSON.parse(readFileSync(join(here,"bim-sheet-ink-wrap-fragment-1651.json"),"utf8"));
const [next]=JSON.parse(readFileSync(join(here,"bim-sheet-ink-linear-fragment-1649.json"),"utf8"));
const selected=bounded?wrapRows[1]:linear?next:row;
const source=readFileSync(join(generated,"sheet-objects",selected.after),"utf8");
assert.equal(sha(source),selected.after);
assert.equal(wrapRows[1].before,next.after);
assert.equal(next.before,row.after);
const sourceAnchor=readFileSync(join(generated,"ame-source.json"));
assert.equal(sha(sourceAnchor),"f0a12f482f69f6aa4188ba8281b478581c5b6199e5b84883105b17b3da28055e");
const {snapshot:frozenRoot}=JSON.parse(sourceAnchor);
const layoutRoot="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📄️sheet-layout";
const helpers=JSON.parse(readFileSync(join(generated,"am/04/stage.json"),"utf8")).objects;
const extract=(path, kind, names)=>{
  const digest=helpers[path], bytes=readFileSync(digest?join(generated,"am/04/objects",digest):join(frozenRoot,path),"utf8");
  if(digest)assert.equal(sha(bytes),digest,path);
  const tree=parser.parse(bytes);
  const body=names.map(name=>{
    const nodes=tree.rootNode.descendantsOfType(kind).filter(node=>node.childForFieldName("name")?.text===name);
    assert.equal(nodes.length,1,name);
    return nodes[0].text;
  }).join("\n");
  tree.delete();
  return body;
};
await Parser.init({locateFile:()=>join(dependency,"web-tree-sitter/tree-sitter.wasm")});
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(join(dependency,"tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const tree=parser.parse(source);
assert.equal(tree.rootNode.hasError(),false);
tree.delete();
const baselineTree=parser.parse(baseline);
const previous=baselineTree.rootNode.descendantsOfType("function_item").find(node=>node.childForFieldName("name")?.text==="table_marks");
assert.ok(previous);
const baselineSchedule=previous.text.replace("fn table_marks(","fn baseline_table_marks(");
baselineTree.delete();
const wrapSources=bounded?readFileSync(join(generated,"sheet-objects",wrapRows[0].after),"utf8"):"";
if(bounded)assert.equal(sha(wrapSources),wrapRows[0].after);
const wrapTree=parser.parse(wrapSources);
const limited=wrapTree.rootNode.descendantsOfType("function_item").find(node=>node.childForFieldName("name")?.text==="wrap_limit")?.text??"";
if(bounded)assert.ok(limited);
wrapTree.delete();
const real=extract(layoutRoot+"/📋️tables/🦀️.rs","function_item",["characters","wrap"])
  +extract(layoutRoot+"/📋️tables/🦀️.rs","const_item",["HEADER_LINES","LEADING","PADDING","CHARACTER"])
  +extract(layoutRoot+"/🦀️.rs","const_item",["NORTH_DROP","NORTH_GAP","NORTH_INSET","NORTH_RADIUS","NORTH_SIZE"])
  +extract(layoutRoot+"/🧾️title-block/🦀️.rs","function_item",["column_edges"])+extract(layoutRoot+"/🧾️title-block/🦀️.rs","const_item",["REVISION_COLUMNS"]);
const vector=JSON.parse(readFileSync(join(here,"bim-sheet-ink-parity.json"),"utf8"));
const rv=n=>Number.isInteger(n)?n+".0":String(n);
const rs=s=>JSON.stringify(s)+".into()";
const option=value=>value===null?"None":"Some("+rs(value)+")";
const maps=object=>"BTreeMap::from(["+Object.entries(object).map(([k,v])=>"("+rs(k)+","+rs(v)+")").join(",")+"])";
const shape=String.raw`
#[derive(Clone,Copy,Debug,PartialEq)] struct PaperRect{x:f64,y:f64,width:f64,height:f64}
impl PaperRect {fn right(&self)->f64{self.x+self.width} fn bottom(&self)->f64{self.y+self.height}}
fn rect(x:f64,y:f64,width:f64,height:f64)->PaperRect{PaperRect{x,y,width,height}}
#[derive(Clone,Copy)] enum TitleField {Project,Number,Title,Scale,DrawnBy,CheckedBy,Date,Revision}
#[derive(Clone)] struct TableColumn {width:f64,key:String,field:Option<String>,heading:String,numeric:bool}
#[derive(Clone)] struct TableLine {cells:Vec<Vec<String>>,group:bool,total:bool,y:f64,height:f64}
#[derive(Clone)] struct TableBlock {rect:PaperRect,header_height:f64,lines:Vec<TableLine>}
#[derive(Clone)] struct PlacedTable {columns:Vec<TableColumn>,blocks:Vec<TableBlock>,text_size:f64}
#[derive(Clone)] struct PlacedViewport {viewport:String,window:PaperRect,label:String,scale:u32,north:Option<f64>,table:Option<PlacedTable>}
struct TitleCell {field:TitleField,rect:PaperRect,value:String}
struct TitleBlock {rect:PaperRect,cells:Vec<TitleCell>}
struct RevisionRow {rect:PaperRect,mark:String,date:String,description:String,author:String}
struct RevisionTable {rect:PaperRect,rows:Vec<RevisionRow>}
struct SheetLayout {frame:PaperRect,viewports:Vec<PlacedViewport>,title_block:TitleBlock,revisions:RevisionTable,clouds:Vec<Vec<(f64,f64)>>}
`;
const wrapCases=JSON.parse(readFileSync(join(here,"bim-sheet-ink-wrap-vectors.json"),"utf8"));
const rustUtf8=value=>"String::from_utf8(vec!["+Array.from(new TextEncoder().encode(value)).join(",")+"]).unwrap()";
const wrapAssertions=bounded?wrapCases.map(({input,most,limit,expected})=>`assert_eq!(wrap_limit(&${rustUtf8(input)},${most},${limit}),${expected.length?"vec!["+expected.map(rustUtf8).join(",")+"]":"Vec::<String>::new()"});`).join("\n"):"";
const stress=bounded?`let huge="木".repeat(1_000_000);assert_eq!(wrap_limit(&huge,12,2),vec!["木".repeat(12),"木".repeat(12)]);for width in 0..11{for limit in 0..7{for text in ["","a b c d","ab cd e","heiße Tür und Fenster","🪨🪟🪵🧱🧰\u{2003}Mauer","aa bbbb ccc d","  repeated\twhite\nspace  ","longunbrokenword"]{assert_eq!(wrap_limit(text,width,limit),wrap(text,width).into_iter().take(limit).collect::<Vec<_>>(),"{text} at {width}/{limit}");}}}`:"";
const main=`
fn compare(layout:&SheetLayout,labels:&TitleLabels){
    use SheetInkGroup::*;
    let eager=sheet_marks(layout,labels);
    let schedules=layout.viewports.iter().filter_map(|view|view.table.as_ref()).flat_map(|table| baseline_table_marks(table,labels)).map(|mark|(Schedules,mark));
    let expected=eager.frame.into_iter().map(|mark|(Frame,mark))
       .chain(schedules)
       .chain(eager.captions.into_iter().map(|mark|(Captions,mark)))
       .chain(eager.north_arrows.into_iter().flat_map(|m|m.marks.into_iter().map(|mark|(NorthArrows,mark))))
       .chain(eager.title_block.into_iter().map(|mark|(TitleBlock,mark)))
       .chain(eager.revisions.into_iter().map(|mark|(Revisions,mark))).collect::<Vec<_>>();
    let mut cursor=SheetInkCursor::new();
    let mut marks=0;
    for _ in 0..(5*expected.len()+200) {
        match cursor.step(layout,labels) {
            SheetInkStep::Mark(group,mark) => {assert_eq!((group,mark),expected[marks]);marks+=1;}
            SheetInkStep::Progress=>{}
            SheetInkStep::Done=>{assert_eq!(marks,expected.len());return;}
        }
    }
    panic!("ink cursor did not finish")
}
fn main(){
   ${wrapAssertions}
   ${stress}
   let columns=vec![${vector.columns.map(col=>`TableColumn{width:${rv(col.width)},key:${rs(col.key)},field:${option(col.field)},heading:${rs(col.heading)},numeric:${col.numeric}}`).join(",")}];
   let lines=vec![${vector.rows.map((row,index)=>`TableLine{cells:vec![${row.cells.map(lines=>"vec!["+lines.map(rs).join(",")+"]").join(",")}],group:${row.group},total:${row.total},y:${rv(8+index*6)},height:6.0}`).join(",")}];
   let schedule=PlacedTable{columns,blocks:vec![TableBlock{rect:rect(13.266,8.0,33.873,30.0),header_height:8.0,lines:lines.clone()},TableBlock{rect:rect(51.5,8.0,33.873,30.0),header_height:8.0,lines}],text_size:2.5};
   let viewports=vec![${vector.captions.map((c,index)=>`PlacedViewport{viewport:${rs(c.id)},window:rect(${rv(index*30)},15.0,28.0,22.0),label:${rs(c.label)},scale:${c.scale},north:${c.north===null?"None":"Some("+rv(c.north)+")"},table:${c.table?"Some(schedule.clone())":"None"}}`).join(",")}];
   let title_block=TitleBlock{rect:rect(100.,40.,55.,27.),cells:vec![${vector.title.map((cell,index)=>`TitleCell{field:TitleField::${cell.field},rect:rect(100.,${rv(40+index*10)},52.,${rv(cell.height)}),value:${rs(cell.value)}}`).join(",")}]};
   let revisions=RevisionTable{rect:rect(100.,70.,54.,20.),rows:vec![${vector.revisions.map(([mark,date,description,author],index)=>`RevisionRow{rect:rect(100.,${rv(76+index*5)},54.,5.),mark:${rs(mark)},date:${rs(date)},description:${rs(description)},author:${rs(author)}}`).join(",")}]};
   let mut layout=SheetLayout{frame:rect(0.,0.,200.,135.),viewports,title_block,revisions,clouds:vec![${vector.clouds.map(cloud=>"vec!["+cloud.map(([x,y])=>"("+rv(x)+","+rv(y)+")").join(",")+"]").join(",")}]};
   ${vector.locales.map(locale=>`{let labels=TitleLabels{total:${rs(locale.total)},headings:${maps(locale.headings)},values:${maps(locale.values)},..TitleLabels::english()};compare(&layout,&labels);}`).join("\n")}
   let large_columns=(0..513).map(|k|TableColumn{width:7.10+f64::from(k%7)*0.041,key:k.to_string(),field:None,heading:format!("Col {k}"),numeric:k%3==0}).collect();
   let large_row=TableLine{cells:(0..513).map(|k|vec![k.to_string(),(k*2).to_string()]).collect(),group:true,total:false,y:3.,height:5.};
   layout.viewports[1].table=Some(PlacedTable{columns:large_columns,blocks:vec![TableBlock{rect:rect(13.266,8.0,33.873,30.0),header_height:8.0,lines:vec![large_row;9]}],text_size:2.5});
   compare(&layout,&TitleLabels::english());
   layout.revisions.rows.clear();
   layout.viewports.clear();
   compare(&layout,&TitleLabels::english());
   println!("Exact sheet ink cursor preserves eager marks with localized wrapped cells, north arrows, revisions and clouds");
}
`;
const ink=source.split("\n").filter(line=>!line.startsWith("//!")&&!line.startsWith("use semio_s_artifact_bim_model_plan_linework")).join("\n")
  .replaceAll(", semio_framework_value::RetireOwned","").replaceAll("#[derive(semio_framework_value::RetireOwned)]","");
using db=new Database(":memory:");
const groups=db.query("select key, json_array_length(value) as n from json_each(?)").all(JSON.stringify(vector));
assert.ok(groups.find(row=>row.key==="rows").n>=4 && groups.find(row=>row.key==="locales").n===2);
const work=mkdtempSync(join(generated,"ink-parity-"));
try {
  const input=join(work,"main.rs"), executable=join(work,process.platform==="win32"?"ink.exe":"ink");
  writeFileSync(input,shape+real+limited+ink+baselineSchedule+main);
  const compiled=Bun.spawnSync(["rustc","--edition=2024","-Awarnings",input,"-o",executable]);
  assert.equal(compiled.exitCode,0,compiled.stderr.toString());
  const run=Bun.spawnSync([executable]);assert.equal(run.exitCode,0,run.stderr.toString());
  console.log(run.stdout.toString().trim());
} finally {rmSync(work,{force:true,recursive:true});}
