/** 🔬️ Runs the authored reidentity projection and verifies the unchanged fields through SQLite. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import data from "./layout-drawing-fork.json" with { type: "json" };

const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const drawing = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any";
const [projection,prepare,publication,arrange,bindings] = await Promise.all([
 readFile(drawing+"/🚪️io/💾️binary/📸️snapshot/🪪️fork-source.rs","utf8"),
 readFile(editor+"/🧵️retained-command-factories/🖼️page-drawing/fork.rs","utf8"),
 readFile(editor+"/🧵️retained-command-factories/🖼️page-drawing/🦀️.rs","utf8"),
 readFile(editor+"/🎮️commands/🗃️arrange-page/🦀️.rs","utf8"),
 readFile(editor+"/🧵️retained-command-factories/🦀️.rs","utf8"),
]);
assert.match(prepare,/\.revision\.is_some_and\(\|revision\| revision != read\.entry\.revision\)/u);
assert.match(prepare,/writer\.advance\(&projected, DrawingForkPackSource::RECORD/u);
assert.match(publication,/ChildEmitPreparation::with_genesis::<DrawingSnapshot,DrawingMutation>/u);
assert.match(arrange,/copy\.background_drawing = drawing;/u);
assert.match(bindings,/apply_with_drawing\([^\n]*self\.page_drawing\.fork_member\(\)/u);
assert.match(bindings,/self\.page_drawing\.attach_fork\(&mut emit\)\?/u);
assert.match(bindings,/tool_id: "arrangePage"[^\n]*PublicationLane::Child/u);
const postRead = prepare.slice(prepare.indexOf("cx.consume_retained(read.progress)?"));
assert.match(postRead, /let demand = writer\.demand\(cx\.retained_grant\(\)\.maximum_copy_bytes\)\?;/u);

const isolated=projection.slice(projection.indexOf("/// 📄️ A Drawing"));
const db=new Database(":memory:");
const saved=JSON.stringify({schema:data.schema,id:data.original,leaf:data.leaf,asset:{key:data.assetKey,bytes:data.assetContent}});
const before=db.query("select json_extract(?1,'$.id') id,json_extract(?1,'$.leaf') leaf,json_extract(?1,'$.asset.key') asset,json_extract(?1,'$.asset.bytes') bytes").get(saved);
const after=db.query("select json_extract(json_set(?1,'$.id',?2),'$.id') id,json_extract(?1,'$.leaf') leaf,json_extract(?1,'$.asset.key') asset,json_extract(?1,'$.asset.bytes') bytes").get(saved,data.copy);
const expectedGrants = data.copyGrants.map(({issued,lookup,remaining,expected}) => {
 const {span} = db.query("SELECT min(?1 - ?2, ?3, 65536) AS span").get(issued,lookup,remaining);
 assert.equal(span,expected);
 return span;
});
db.close();
const generated=join(import.meta.dir,"🗑️generated");
await mkdir(generated,{recursive:true});
const scratch=await mkdtemp(join(generated,"drawing-fork-"));
const source=join(scratch,"fork.rs"),binary=join(scratch,process.platform==="win32"?"fork.exe":"fork");
const lit=value=>"r#\""+value+"\"#";
try{
 await writeFile(source,`
#[derive(Debug)] enum ValueRefusalKind { InvalidValue }
#[derive(Debug)] struct ValueError;
impl ValueError { fn literal(_:ValueRefusalKind,_:&str)->Self{Self} }
fn projection_path_error()->ValueError{ValueError}
struct Field { key:&'static str, id:u16 }
struct BorrowedRecordSpec { fields:&'static [Field] }
trait BorrowedDslRecord { const RECORD:BorrowedRecordSpec; }
enum FieldProjectionView<'a> { Record(&'static [u16]), Text(&'a str) }
trait FieldProjectionSource {
 fn projection_identity(&self)->usize;
 fn projection_view(&self,path:&[usize])->Result<FieldProjectionView<'_>,ValueError>;
 fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>;
}
struct DrawingSnapshot;
impl BorrowedDslRecord for DrawingSnapshot {
 const RECORD:BorrowedRecordSpec=BorrowedRecordSpec{fields:&[
  Field{key:"title",id:2},Field{key:"schema",id:3},Field{key:"id",id:9},
  Field{key:"leaf",id:17},Field{key:"asset",id:28}]};
}
impl FieldProjectionSource for DrawingSnapshot {
 fn projection_identity(&self)->usize{17}
 fn projection_view(&self,p:&[usize])->Result<FieldProjectionView<'_>,ValueError>{
  use FieldProjectionView::*;
  Ok(match p{[]=>Record(&[3,9,17,28]),[0]=>Text(${lit(data.schema)}),[1]=>Text(${lit(data.original)}),
    [2]=>Text(${lit(data.leaf)}),[3,0]=>Text(${lit(data.assetContent)}),_=>return Err(ValueError)})
 }
 fn projection_key(&self,p:&[usize],i:usize)->Result<&str,ValueError>{
  if p==[3]&&i==0{Ok(${lit(data.assetKey)})}else{Err(ValueError)}
 }
}
${isolated}
fn inspect(source:&impl FieldProjectionSource){
 let field=|ordinal:&[usize]| match source.projection_view(ordinal).unwrap(){
  FieldProjectionView::Text(text)=>text,_=>panic!("expected a text field")
 };
 assert_eq!(field(&[0]),${lit(data.schema)});
 println!("{}|{}|{}|{}",field(&[1]),field(&[2]),source.projection_key(&[3],0).unwrap(),field(&[3,0]));
}
fn main(){
 let drawing=DrawingSnapshot;
 let fork=DrawingForkPackSource::new(&drawing,${lit(data.copy)}).unwrap();
 assert!(DrawingForkPackSource::new(&drawing,"").is_err());
 assert!(fork.projection_view(&[1,0]).is_err());
 assert_eq!(drawing.projection_identity(),fork.projection_identity());
 inspect(&drawing);inspect(&fork);
}
`);
 let child=Bun.spawn(["rustc","--edition=2024",source,"-o",binary],{stdout:"pipe",stderr:"pipe"});
 assert.equal(await child.exited,0,await new Response(child.stderr).text());
 child=Bun.spawn([binary],{stdout:"pipe",stderr:"pipe"});
 const [output,status]=await Promise.all([new Response(child.stdout).text(),child.exited]);
 assert.equal(status,0);
 assert.deepEqual(output.trimEnd().split(/\r?\n/u),[Object.values(before).join("|"),Object.values(after).join("|")]);
 console.log(JSON.stringify({retainedIdentity:data.original,newIdentity:data.copy,fieldsPreserved:3,atomicPublicationWired:true,expectedGrants}));
}finally{await rm(scratch,{recursive:true,force:true});}
