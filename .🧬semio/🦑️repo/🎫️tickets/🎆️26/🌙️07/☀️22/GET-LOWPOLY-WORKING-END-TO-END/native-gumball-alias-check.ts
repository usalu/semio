/** 🎯️ Checks the actual WGPU gesture target and probe predicate against authored instance aliases. */
import { strict as assert } from "node:assert";
import { mkdirSync, writeFileSync } from "node:fs";
import { Database } from "bun:sqlite";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧲️cursors/🕹️gumball-and-brush/🦀️.rs";
const fixture = await Bun.file("🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🎯️component-highlights/🔣️.json").json();
const text = await Bun.file(root).text();
const start = text.indexOf("pub struct WorldGumballTarget {");
const end = text.indexOf("pub struct WorldGumballPickCursor", start);
const probe = text.match(/\.filter\(\|entry\| entry\.revision == self\.revision && entry\.kind == WorldInteractionObjectKind::Instance && [^\n]+?\) \{/u)?.[0];
assert(start >= 0 && end > start && probe);
const predicate = probe.slice(".filter(".length, -") {".length);
const rust = `
use std::collections::HashMap;
const WORLD_COMPONENT_TARGET_BYTE_CAPACITY:usize=256;
#[derive(Clone,Copy,PartialEq)] struct WorldInteractionObjectToken;
#[derive(Clone,Copy,PartialEq)] enum WorldInteractionObjectKind { Instance }
struct Entry { revision:u64,kind:WorldInteractionObjectKind,id:String }
struct Registry { entry: Entry }
impl Registry { fn resolve(&self,_:WorldInteractionObjectToken)->Option<&Entry>{Some(&self.entry)} }
struct WorldInteractionState { interaction_objects: Registry, instance_interaction_ids:HashMap<String,String> }
struct WorldGumballState { gumball_selection_ids:Vec<String> }
struct WorldSceneState;
#[derive(Clone,Copy)] enum WorldComponentKind { Vertex,Edge,Face }
impl WorldComponentKind { fn as_str(&self)->&str{match self{Self::Vertex=>"vertex",Self::Edge=>"edge",Self::Face=>"face"}} }
struct WorldComponentAddress<'a> { object:&'a str, good:bool }
impl<'a> WorldComponentAddress<'a> { fn parse(id:&'a str,kind:&str)->Option<Self>{let (head,label)=id.split_once('~').map_or((id,None),|(a,b)|(a,Some(b)));let (prefix,_) = head.rsplit_once('.')?;let (object,actual)=prefix.rsplit_once('.')?;(actual==kind).then_some(Self{object,good:label.is_none_or(|value|value=="7~rev")})} fn matches_registry(&self,_:&WorldInteractionState,_:&WorldSceneState,_:&Entry)->bool{self.good} }
fn instance_interaction_id<'a>(state:&'a WorldInteractionState,id:&'a str)->&'a str {state.instance_interaction_ids.get(id).map_or(id,String::as_str)}
${text.slice(start, end)}
struct Cursor { revision:u64 }
fn probes(self_:&Cursor,entry:&Entry,address:&WorldComponentAddress,interaction_state:&WorldInteractionState)->bool { let self_ = self_; let check = ${predicate.replaceAll("self.revision", "self_.revision").replace("|entry|", "|entry: &&Entry|")}; check(&entry) }
fn main() {
 let interaction=WorldInteractionState{interaction_objects:Registry{entry:Entry{revision:1,kind:WorldInteractionObjectKind::Instance,id:"a".into()}},instance_interaction_ids:[("a".into(),"lowpoly-document.a".into())].into_iter().collect()};
 let scene=WorldSceneState; let cursor=Cursor{revision:1};
 for (kind,label) in [(WorldComponentKind::Vertex,"vertex"),(WorldComponentKind::Edge,"edge"),(WorldComponentKind::Face,"face")] {
  let id=format!("lowpoly-document.a.{}.0",label); let state=WorldGumballState{gumball_selection_ids:vec![id.clone()]}; let address=WorldComponentAddress::parse(&id,label).unwrap();
  assert!(probes(&cursor,&interaction.interaction_objects.entry,&address,&interaction));
  let target=WorldGumballTarget::new(WorldInteractionObjectToken,Some(0),&id).unwrap(); assert_eq!(target.text(&state,&interaction,&scene,Some(kind)),Some(id.as_str()));
  let changed=WorldGumballState{gumball_selection_ids:vec![format!("lowpoly-document.a.{}.1",label)]}; assert!(target.text(&changed,&interaction,&scene,Some(kind)).is_none());
  let bad=format!("{}~8~rev",id); let bad_state=WorldGumballState{gumball_selection_ids:vec![bad.clone()]}; let bad_target=WorldGumballTarget::new(WorldInteractionObjectToken,Some(0),&bad).unwrap(); assert!(bad_target.text(&bad_state,&interaction,&scene,Some(kind)).is_none());
 }
}`;
assert.equal(fixture.instances[0].id, "a");
const oracle = new Database(":memory:");
oracle.exec("CREATE TABLE instances (physical TEXT, address TEXT UNIQUE)");
for (const instance of fixture.instances) oracle.run("INSERT INTO instances VALUES (?,?)", [instance.id, instance.interactionId]);
for (const row of fixture.cases) for (const [index, target] of row.targets.entries()) {
 const match = /^(.*)\.(?:vertex|edge|face)\.\d+$/u.exec(target);
 assert(match);
 assert.equal(oracle.query("SELECT physical FROM instances WHERE address = ?").get(match[1])?.physical, fixture.instances[index].id);
}
oracle.close();
const dir = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/🗑️generated/native-gumball-alias";
mkdirSync(dir, {recursive:true}); writeFileSync(`${dir}/main.rs`,rust);
const compile=Bun.spawnSync(["rustup","run","stable","rustc","--edition","2024",`${dir}/main.rs`,"-o",`${dir}/main`],{env:process.env,stderr:"pipe"});
assert.equal(compile.exitCode,0,compile.stderr.toString());
const run=Bun.spawnSync([`${dir}/main`],{stderr:"pipe"});
assert.equal(run.exitCode,0,run.stderr.toString());
console.log("Native gumball probe and retained targets resolve qualified vertex, edge and face IDs, while rejecting changed targets and source labels.");
