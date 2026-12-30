/** 🔬️ Tests the real Layout frame resolution against independently queried document membership. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./layout-panel-selection.json" with { type: "json" };

const base = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any";
const command = base+"/✏️editor/🎮️commands/⏭️select-frame";
const keyboardFixture = JSON.parse(await readFile(command+"/🧪️keyboard.json","utf8"));
assert.equal(keyboardFixture.frameCount,fixture.frameCount);
const {rootEndsBefore,childEndsBefore} = keyboardFixture;
const extract = (source,name) => {
  const match=new RegExp("^pub fn "+name+"\\b[\\s\\S]*?^\\}","mu").exec(source);
  assert.ok(match,`Missing authored ${name} entry`);
  return match[0];
};
const [groups,select,schema,panel,retained,app,bridge,commandTable,scope] = await Promise.all([
  readFile(base+"/🧬️schema/🧺️groups/🦀️.rs","utf8"),
  readFile(command+"/🦀️.rs","utf8"),
  readFile(command+"/🧬️schema/🧭️panel-members.json","utf8"),
  readFile(base+"/✏️editor/📌️panels/🗿️artifact/🦀️.rs","utf8"),
  readFile(base+"/✏️editor/🧵️retained-command-factories/🦀️.rs","utf8"),
  readFile(base+"/✏️editor/🧱️create-layout-app/🦀️.rs","utf8"),
  readFile(base+"/✏️editor/🔀️args-bridge/🦀️.rs","utf8"),
  readFile(base+"/✏️editor/🦀️.rs","utf8"),
  readFile(base+"/✏️editor/🎮️commands/🧺️selection-scope/🦀️.rs","utf8"),
]);
const keyboardScope = ["group_members","entered_group"];
const build=[
  ...["group","direct_group","is_within","holds_frame","outer_group","group_frame_ids"].map(name=>extract(groups,name)),
  ...keyboardScope.map(name=>extract(scope,name)),
  extract(select,"document_members"),extract(select,"step"),
].join("\n");
for (const source of [panel,app,bridge,commandTable]) assert.match(source,/"selectDocumentMembers"/u);
assert.match(retained,/tool_id: "selectDocumentMembers", lanes: &\[ArtifactToolPublicationLane::Interaction\]/u);
assert.match(retained,/tools: \[[^\n]*"selectDocumentMembers"/u);
assert.match(retained,/LayoutCommand::SelectDocumentMembers\(_\)[^\n]*=> \{\}/u);
assert.match(select,/#\[value\(default\)\]\s+pub page_id: Option<String>/u);
const arm = /LayoutCommand::SelectDocumentMembers\(payload\) => \{([\s\S]*?)^        \}/mu.exec(retained)?.[1];
assert.ok(arm, "Missing retained selection dispatch");
const validate = new Ajv({strict:true}).compile(JSON.parse(schema));
const groupRequest={id:fixture.groupRoot,pageId:fixture.firstPage},linkRequest={id:fixture.link};
assert.ok(validate(groupRequest)&&validate(linkRequest));
assert.ok(!validate({...groupRequest,targets:[]}));

const db = new Database(":memory:");
db.exec("create table groups(id text primary key,parent text); create table frame(page int, ord int, id text, owner text, link text)");
const groupInsert=db.query("insert into groups values(?,?)");
groupInsert.run(fixture.groupRoot,null);
groupInsert.run(fixture.groupChild,fixture.groupRoot);
groupInsert.run(fixture.disconnectedGroup,null);
const frameInsert=db.query("insert into frame values(?,?,?,?,?)");
for(let n=0;n<fixture.frameCount;n++)frameInsert.run(0,n,`frame-${n}`,n<rootEndsBefore?fixture.groupRoot:n<childEndsBefore?fixture.groupChild:fixture.disconnectedGroup,n%2===0?fixture.link:null);
for(let n=0;n<fixture.secondPageCount;n++)frameInsert.run(1,n,`next-${n}`,null,n%2===0?fixture.link:null);
const group=db.query("with recursive nested(id) as (select ?1 union all select g.id from groups g join nested n on g.parent=n.id) select id from frame where page=0 and owner in (select id from nested) order by ord").all(fixture.groupRoot).map(row=>row.id);
const link=db.query("select id from frame where link=? order by page,ord").all(fixture.link).map(row=>row.id);
const keyboard=keyboardFixture.keyboard.map(({selected,forward,expected})=>{
  const ids=db.query(`
    WITH RECURSIVE held(id) AS (SELECT owner FROM frame WHERE page=0 AND ord=?1),
      children(id, unit) AS (
        SELECT id, id FROM groups WHERE parent=(SELECT id FROM held)
        UNION ALL SELECT g.id, c.unit FROM groups g JOIN children c ON g.parent=c.id
      ),
      scope(id,ord,unit) AS (
        SELECT f.id, f.ord, coalesce(c.unit, f.id)
        FROM frame f LEFT JOIN children c ON c.id=f.owner
        WHERE f.page=0 AND (c.id IS NOT NULL OR f.owner=(SELECT id FROM held))
      ),
      units(unit,at) AS (SELECT unit,min(ord) FROM scope GROUP BY unit),
      picked(unit) AS (
        SELECT unit FROM units
        ORDER BY CASE WHEN (?2 AND at>?1) OR (NOT ?2 AND at<?1) THEN 0 ELSE 1 END,
          CASE WHEN ?2 THEN at ELSE -at END LIMIT 1
      )
    SELECT id FROM scope WHERE unit=(SELECT unit FROM picked) ORDER BY ord`).all(selected,+forward).map(row=>row.id);
  const ordinals=typeof expected==="number"?[expected]:Array.from({length:expected.end-expected.start},(_,i)=>expected.start+i);
  assert.deepEqual(ids,ordinals.map(offset=>"frame-"+offset));
  return ids;
});
db.close();
assert.equal(group.length,fixture.expectedGroupCount);
assert.equal(link.length,fixture.expectedLinkCount);

const generated=join(import.meta.dir,"🗑️generated");
await mkdir(generated,{recursive:true});
const scratch=await mkdtemp(join(generated,"panel-selection-"));
const source=join(scratch,"select.rs"),binary=join(scratch,process.platform==="win32"?"select.exe":"select");
const str=value=>JSON.stringify(value);
try{
  await writeFile(source,`
use std::collections::{HashMap, HashSet};
struct Frame { id: String, link: Option<String> }
impl Frame { fn id(&self) -> &str { &self.id } fn link_id(&self) -> Option<&str> { self.link.as_deref() } }
struct FrameGroup { id: String, parent_id: Option<String>, frame_ids: Vec<String> }
struct Page { id: String, groups: Vec<FrameGroup>, frames: Vec<Frame> }
struct Link { id: String }
struct LayoutSnapshot { pages: Vec<Page>, links: Vec<Link> }
struct SelectDocumentMembers { id: String, page_id: Option<String> }
type Fault = &'static str;
struct NamedFault;
impl NamedFault { fn fault(&self)->Fault{"selection fault"} }
const NOTHING_SELECTABLE:NamedFault=NamedFault;
const PAGE_UNKNOWN:NamedFault=NamedFault;
#[derive(Default)] struct Arranged{select:Vec<String>}
fn reading_order<'a>(_:&LayoutSnapshot,page:&'a Page)->Vec<&'a str>{page.frames.iter().map(Frame::id).collect()}
extern crate self as semio_plugin;
extern crate self as semio_s_artifact_layout_layout_editor_commands;
const LAYOUT_INTERACTION_ELEMENTS: &str = "elements";
const LAYOUT_GRANULARITY_ELEMENT: &str = "frame";
struct InteractionWrite { domain: String, granularity: String, ids: Vec<String> }
impl InteractionWrite {
 fn replace(domain: &str, granularity: &str, ids: Vec<String>) -> Self { Self { domain:domain.into(), granularity:granularity.into(), ids } }
}
#[derive(Default)]
struct Emit { interaction_writes: Vec<InteractionWrite> }
mod select_frame { pub(super) use crate::document_members; }
fn run_selection(document:&LayoutSnapshot,payload:&SelectDocumentMembers)->Option<Result<Emit,()>> { ${arm} }
${build}
fn frame(id:String,n:usize) -> Frame { Frame{id,link:(n%2==0).then(|| ${str(fixture.link)}.into())} }
fn main(){
 let first=(0..${fixture.frameCount}).map(|n|frame(format!("frame-{n}"),n)).collect();
 let second=(0..${fixture.secondPageCount}).map(|n|frame(format!("next-{n}"),n)).collect();
 let frames=(0..${rootEndsBefore}).map(|n|format!("frame-{n}")).collect();
 let children=(${rootEndsBefore}..${childEndsBefore}).map(|n|format!("frame-{n}")).collect();
 let other=(${childEndsBefore}..${fixture.frameCount}).map(|n|format!("frame-{n}")).collect();
 let doc=LayoutSnapshot{links:vec![Link{id:${str(fixture.link)}.into()}],pages:vec![
  Page{id:${str(fixture.firstPage)}.into(),frames:first,groups:vec![
   FrameGroup{id:${str(fixture.groupRoot)}.into(),parent_id:None,frame_ids:frames},
   FrameGroup{id:${str(fixture.groupChild)}.into(),parent_id:Some(${str(fixture.groupRoot)}.into()),frame_ids:children},
   FrameGroup{id:${str(fixture.disconnectedGroup)}.into(),parent_id:None,frame_ids:other}]},
  Page{id:${str(fixture.secondPage)}.into(),frames:second,groups:vec![]}]};
 for (id,page_id) in [(${str(fixture.groupRoot)},Some(${str(fixture.firstPage)})),(${str(fixture.link)},None),("gone",None)] {
  let command=SelectDocumentMembers{id:id.into(),page_id:page_id.map(str::to_string)};
  let output=run_selection(&doc,&command).unwrap().unwrap();
  assert!(output.interaction_writes.len()<=1);
  let selected=output.interaction_writes.into_iter().next().map(|write|{
    assert_eq!(write.domain,LAYOUT_INTERACTION_ELEMENTS);
    assert_eq!(write.granularity,LAYOUT_GRANULARITY_ELEMENT);
    write.ids
  }).unwrap_or_default();
  println!("{}",selected.join(","));
 }
 for (from,forward) in [${keyboardFixture.keyboard.map(({selected,forward})=> "("+selected+","+forward+")").join(",")}] {
  let selected=step(&doc,&[format!("frame-{from}")],&doc.pages[0].id,forward).unwrap();
  println!("{}",selected.select.join(","));
 }
}
`);
  let child=Bun.spawn(["rustc","--edition=2024",source,"-o",binary],{stdout:"pipe",stderr:"pipe"});
  assert.equal(await child.exited,0,await new Response(child.stderr).text());
  child=Bun.spawn([binary],{stdout:"pipe",stderr:"pipe"});
  const [lines,status]=await Promise.all([new Response(child.stdout).text(),child.exited]);
  assert.equal(status,0);
  assert.deepEqual(lines.trimEnd().split(/\r?\n/u),[group.join(","),link.join(","),"",...keyboard.map(ids=>ids.join(","))]);
  console.log(JSON.stringify({groupSelection:group.length,linkSelection:link.length,keyboard:keyboard.map(ids=>({first:ids[0],count:ids.length})),requestBytes:[groupRequest,linkRequest].map(value=>Buffer.byteLength(JSON.stringify(value)))}));
}finally{await rm(scratch,{recursive:true,force:true});}
