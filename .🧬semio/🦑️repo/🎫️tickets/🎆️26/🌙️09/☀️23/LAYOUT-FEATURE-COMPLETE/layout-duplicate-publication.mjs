/** 🧾️ Exercises the authored Duplicate Selection publication function over two threaded pages. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/👯️duplicate-selection";
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/thread-schedule.json"), "utf8")).find(row => row.page);
assert.ok(fixture);
const source = readFileSync(join(owner, "🦀️.rs"), "utf8");
const owners = ["copy_of", "copy_schedule", "repeated_offset", "apply"];
const functions = owners.map(name => {
  const match = source.match(new RegExp("^(?:pub )?fn " + name + "\\b[\\s\\S]*?^\\}", "mu"));
  assert.ok(match, name);
  return match[0];
}).join("\n");
const generated = fileURLToPath(new URL("./🗑️generated/layout-duplicate-publication", import.meta.url));
mkdirSync(generated, { recursive: true });
const rust = join(generated, "fixture.rs");
const binary = join(generated, process.platform === "win32" ? "publication.exe" : "publication");
const pageRows = Array.from(new Set(fixture.page)).map(page =>
  'Page{id:format!("page-{}",' + page + '),groups:vec![],frames:vec!['
  + fixture.next.flatMap((next, index) => fixture.page[index] === page ? [
    '{ let mut row=text(' + index + '); if let Frame::Text { thread_next, .. }=&mut row { *thread_next='
    + (next === null ? 'None' : 'Some(' + next + '_usize.to_string())')
    + '; } row }',
  ] : []).join(",") + ']}'
);
writeFileSync(rust, [
"use std::collections::{btree_map::Entry, BTreeMap, BTreeSet, HashMap};",
"#[derive(Clone)] pub struct Bounds { x: f64, y: f64 }",
"#[derive(Clone)] pub enum Frame { Rect{id:String,bounds:Bounds}, Image{id:String,bounds:Bounds}, Card{id:String,bounds:Bounds}, Text{id:String,bounds:Bounds,thread_next:Option<String>,story_id:String} }",
"impl Frame { fn id(&self)->&str { match self { Self::Text{id,..} | Self::Rect{id,..} | Self::Image{id,..} | Self::Card{id,..} => id } } fn bounds(&self)->&Bounds {match self { Self::Text{bounds,..} | Self::Rect{bounds,..} | Self::Image{bounds,..} | Self::Card{bounds,..} => bounds }} fn layer_id(&self)->&str { \"layer\" } }",
"#[derive(Clone)] struct Story { id:String, content:String }",
"struct Page { id:String, frames:Vec<Frame>, groups:Vec<Group> }",
"struct Group { id:String,name:String }",
"pub struct LayoutSnapshot { pages:Vec<Page>, stories:Vec<Story> }",
"pub type Fault = &'static str; struct Missing; static STORY_UNKNOWN: Missing = Missing; impl Missing { fn fault(&self)->Fault { \"missing story\" } }",
"#[derive(Default)] pub struct LayoutDuplicateRun { sources:Vec<String>, copies:Vec<String> }",
"#[derive(Default)] pub struct Arranged { skipped:bool, mutations:Vec<LayoutMutation>, select:Vec<String> }",
"enum LayoutMutation { CreateStory(CreateStory), CreateFrame(CreateFrame), AddGroupFrames(AddGroupFrames), GroupFrames(GroupFrames) }",
"struct CreateStory { story:Story,index:Option<usize> }",
"struct CreateFrame { page_id:String,frame:Frame,index:Option<usize>,layer_id:Option<String> }",
"struct AddGroupFrames { page_id:String,id:String,targets:Vec<String> }",
"struct GroupFrames { page_id:String,id:String,name:String,parent_id:Option<String>,targets:Vec<String> }",
"fn selected_by_page<'a>(doc:&'a LayoutSnapshot,selected:&[String])->Result<Vec<(&'a Page,Vec<&'a Frame>)>,Fault> { Ok(doc.pages.iter().map(|page| (page,page.frames.iter().filter(|frame|selected.iter().any(|id|id==frame.id())).collect())).collect()) }",
"fn entered_group<'a>(_:&'a Page,_:&[String])->Option<&'a str>{None}",
"fn movable(_: &LayoutSnapshot, _: &Page, _: &Frame)->bool{true}",
"fn copied_groups<'a>(_:&'a [Group],_:&[Frame],_:&[(String,String)])->Vec<(&'a Group, Vec<String>)>{Vec::new()}",
"const OFFSET:f64=12.0;",
functions,
"fn text(id:usize)->Frame { Frame::Text { id:id.to_string(), bounds:Bounds{x:0.0,y:0.0}, story_id:\"text\".into(), thread_next:None } }",
"fn main(){ let mut doc=LayoutSnapshot { pages:vec!["+pageRows.join(",")+"],stories:vec![Story{id:\"text\".into(),content:\"Article\".into()}] };",
"let selected=vec!["+fixture.next.map((_, at) => at+"_usize.to_string()").join(",")+"];",
"let (arranged,run)=apply(&doc,&selected,None,|_,id|Ok(format!(\"{id}-copy\"))).expect(\"duplicate\");",
"println!(\"selection\\t{}\",run.copies.join(\",\")); assert_eq!(arranged.select,run.copies);",
"for mutation in arranged.mutations { match mutation {",
"LayoutMutation::CreateStory(row)=>{ println!(\"story\\t{}\\t{}\",row.story.id,row.story.content); doc.stories.push(row.story); },",
"LayoutMutation::CreateFrame(row)=>{ let Frame::Text{thread_next,story_id,..}=&row.frame else {panic!(\"fixture text\")};",
"if let Some(next)=thread_next { assert!(doc.pages.iter().flat_map(|page|&page.frames).any(|frame|frame.id()==next)); }",
"assert!(doc.stories.iter().any(|story|&story.id==story_id));",
"let page=doc.pages.iter_mut().find(|page|page.id==row.page_id).unwrap();",
"println!(\"frame\\t{}\\t{}\\t{}\\t{}\\t{}\",page.id,row.frame.id(),row.index.unwrap(),story_id,thread_next.as_deref().unwrap_or(\"-\"));",
"page.frames.insert(row.index.unwrap(),row.frame); }, _=>panic!(\"unexpected mutation\"), } }",
"for page in &doc.pages { println!(\"page\\t{}\\t{}\",page.id,page.frames.iter().map(Frame::id).collect::<Vec<_>>().join(\",\")); } }"
].join("\n"));
execFileSync("rustc", ["--edition=2024", "-Awarnings", rust, "-o", binary]);
const result = execFileSync(binary, {encoding:"utf8"}).trim().split(/\r?\n/u);
const pages = Array.from(new Set(fixture.page));
const selected = fixture.next.map((_, at) => at + "-copy");
const expectedSteps = fixture.schedule.map(([at, earlier]) => [
  "frame", "page-"+fixture.page[at], at+"-copy", fixture.page.filter(page => page === fixture.page[at]).length+earlier,
  "text-copy", fixture.next[at] === null ? "-" : fixture.next[at]+"-copy",
].join("\t"));
assert.deepEqual(result, [
  ["selection",selected.join(",")].join("\t"), ["story","text-copy","Article"].join("\t"), ...expectedSteps,
  ...pages.map(page => {
    const originals = fixture.page.flatMap((owner, at) => owner === page ? [String(at)] : []);
    return ["page","page-"+page,[...originals,...originals.map(id => id+"-copy")].join(",")].join("\t");
  }),
]);
console.log(JSON.stringify({pages:pages.length, copiedFrames:selected.length, stories:1, threads:fixture.next.filter(id => id !== null).length}));
