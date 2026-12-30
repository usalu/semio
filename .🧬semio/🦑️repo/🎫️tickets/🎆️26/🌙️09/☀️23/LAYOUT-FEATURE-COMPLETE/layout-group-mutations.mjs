/** 🧾️ Compares Layout group edits and refusals with a SQLite-backed page-group reference. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";
const base = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any";
const fixture = JSON.parse(readFileSync(join(base,"🧪️tests/🧫️fixtures/🧺️groups/🔣️.json"),"utf8"));
const fixtures = fixture.cases.map(row => ({...row, frames:row.before.pages[0].frames.map(frame => frame.id), before:row.before.pages[0].groups ?? []}));
const tagOf = row => Object.entries(row.mutation)[0];
const invariant = "mutation.invariant", missing = "mutation.target-missing", mismatch = "mutation.target-mismatch";
const sql = new Database(":memory:");
sql.run("CREATE TABLE groups (id TEXT, parent TEXT, frames TEXT)");
const load = groups => {
  sql.run("DELETE FROM groups");
  for (const row of groups) sql.query("INSERT INTO groups VALUES (?,?,?)").run(row.id,row.parentId,JSON.stringify(row.frameIds));
};
const descendants = sql.query("WITH RECURSIVE nested(id) AS (SELECT ?1 UNION SELECT child.id FROM groups child JOIN nested parent ON child.parent=parent.id) SELECT f.value AS id FROM nested JOIN groups USING(id), json_each(groups.frames) f");
const findContainer = sql.query("WITH RECURSIVE tree(root,id) AS (SELECT id,id FROM groups WHERE parent IS ?1 UNION SELECT tree.root,child.id FROM tree JOIN groups child ON child.parent=tree.id) SELECT tree.root FROM tree JOIN groups USING(id), json_each(groups.frames) f WHERE f.value=?2 LIMIT 1");
const cycle = sql.query("WITH RECURSIVE parents(source,target) AS (SELECT id,parent FROM groups WHERE parent IS NOT NULL UNION SELECT parents.source,g.parent FROM parents JOIN groups g ON g.id=parents.target WHERE g.parent IS NOT NULL) SELECT 1 FROM parents WHERE source=target LIMIT 1");
const isIncreasing = rows => rows.every((id,at) => at===0 || rows[at-1] < id);
const isDistinct = rows => new Set(rows).size===rows.length;
const order = groups => groups.sort((a,b) => a.id < b.id ? -1 : Number(a.id > b.id));
function reference(row) {
  const groups = structuredClone(row.before);
  const [kind,p] = tagOf(row);
  load(groups);
  const group = id => groups.find(row => row.id===id);
  const has = id => row.frames.includes(id);
  const direct = id => groups.find(row => row.frameIds.includes(id))?.id ?? null;
  const members = id => descendants.all(id).map(row => row.id);
  if (kind === "GroupFrames") {
    if (!p.id.trim() || !p.targets.length || !isDistinct(p.targets)) return invariant;
    if (group(p.id)) return mismatch;
    if (p.parentId !== null && !group(p.parentId)) return missing;
    if (!p.targets.every(has)) return missing;
    const wrapped = new Set(), loose = [];
    for (const frame of p.targets) {
      if (direct(frame) === p.parentId) { loose.push(frame); continue; }
      const child = findContainer.get(p.parentId,frame);
      if (!child || members(child.root).some(id => !p.targets.includes(id))) return mismatch;
      wrapped.add(child.root);
    }
    const parent = group(p.parentId);
    if (parent) parent.frameIds = parent.frameIds.filter(id => !loose.includes(id));
    for (const id of wrapped) group(id).parentId = p.id;
    groups.push({id:p.id,name:p.name,parentId:p.parentId,frameIds:loose.sort()});
    return order(groups);
  }
  if (kind === "UngroupFrames") {
    const held = group(p.id);
    if (!held) return missing;
    for (const child of groups.filter(child => child.parentId === held.id)) child.parentId = held.parentId;
    const parent = group(held.parentId);
    if (parent) parent.frameIds.push(...held.frameIds), parent.frameIds.sort();
    return groups.filter(child => child.id !== held.id);
  }
  if (kind === "RenameGroup") {
    const held = group(p.id);
    if (!held) return missing;
    held.name = p.name;
    return groups;
  }
  if (kind === "AddGroupFrames") {
    if (!p.targets.length || !isDistinct(p.targets)) return invariant;
    const held = group(p.id);
    if (!held || !p.targets.every(has)) return missing;
    if (p.targets.some(id => direct(id)!==null)) return mismatch;
    held.frameIds = held.frameIds.concat(p.targets).sort();
    return groups;
  }
  if (kind === "DeleteFrame") {
    const kept = groups.filter(group => members(group.id).some(id => id !== p.frameId && has(id)));
    for (const group of kept) group.frameIds = group.frameIds.filter(id => id !== p.frameId);
    return kept;
  }
  assert.equal(kind,"SetPageGroups");
  const next = p.groups;
  const frames = next.flatMap(group => group.frameIds);
  if (!isIncreasing(next.map(group => group.id)) || !isDistinct(frames)) return invariant;
  for (const group of next) {
    if (!group.id.trim() || !isIncreasing(group.frameIds) || !group.frameIds.every(has)) return invariant;
    if (!group.frameIds.length && !next.some(child => child.parentId === group.id)) return invariant;
    if (group.parentId !== null && !next.some(parent => parent.id === group.parentId)) return invariant;
  }
  load(next);
  return cycle.get() ? invariant : next;
}
try {
  for (const row of fixtures) assert.deepEqual(reference(row), row.accepted ? row.groups : row.code,row.name);
} finally { sql.close(); }

const model = readFileSync(join(base,"🧬️schema/🧺️groups/🦀️.rs"),"utf8");
const validation = readFileSync(join(base,"🧬️schema/✅️validation/🦀️.rs"),"utf8");
const validate = validation.match(/^pub fn validate_page_groups\b[\s\S]*?^\}/mu)?.[0];
assert.ok(validate);
const generated = fileURLToPath(new URL("./🗑️generated/layout-group-mutations", import.meta.url));
mkdirSync(generated,{recursive:true});
const rust = join(generated,"fixture.rs"), binary = join(generated,process.platform==="win32"?"group-mutations.exe":"group-mutations");
const strings = rows => rows.map(value => JSON.stringify(value)+".into()").join(",");
const parent = id => id===null ? "None" : "Some("+JSON.stringify(id)+")";
const groups = rows => rows.map(row => "FrameGroup { id:"+JSON.stringify(row.id)+".into(), name:"+JSON.stringify(row.name)+".into(), parent_id:"+parent(row.parentId)+".map(str::to_owned), frame_ids:vec!["+strings(row.frameIds)+"] }").join(",");
const change = row => {
  const [kind,p] = tagOf(row);
  const id = "id:"+JSON.stringify(p.id);
  if(kind==="GroupFrames")return "Group {"+id+", name:"+JSON.stringify(p.name)+",parent_id:"+parent(p.parentId)+", targets:&vec!["+strings(p.targets)+"] }";
  if(kind==="UngroupFrames")return "Ungroup {"+id+"}";
  if(kind==="RenameGroup")return "Rename {"+id+", name:"+JSON.stringify(p.name)+"}";
  if(kind==="AddGroupFrames")return "Join {"+id+", targets:&vec!["+strings(p.targets)+"]}";
  if(kind==="DeleteFrame")return "Without {frame_id:"+JSON.stringify(p.frameId)+"}";
  return "Set {groups:&vec!["+groups(p.groups)+"]}";
};
writeFileSync(rust,[
"pub struct Frame(String); impl Frame { pub fn id(&self)->&str{&self.0} }",
"#[derive(PartialEq,Debug)] pub struct FrameGroup { id:String,name:String,parent_id:Option<String>,frame_ids:Vec<String> }",
"mod validation { use super::*; type Validation=Result<(),&'static str>; fn require(yes:bool,msg:&'static str)->Validation { if yes {Ok(())}else{Err(msg)} }",
validate,"}",
"mod model {",model,"}",
"fn inspect(change:model::GroupChange<'_>, before:&[FrameGroup], frames:&[Frame]) {",
"if let Some((code,_))=change.refusal(before,frames) { println!(\"{}\",code);return; }",
"let after=change.built(before,frames); assert_eq!(change.bytes(before,frames),model::copy_bytes(&after));",
"let groups=after.iter().map(|g|g.id.clone()+\"|\"+&g.name+\"|\"+g.parent_id.as_deref().unwrap_or(\"_\")+\"|\"+&g.frame_ids.join(\",\")).collect::<Vec<_>>().join(\";\"); println!(\"accept:{}\",groups); }",
"fn main(){",
fixtures.map(row => "inspect(model::GroupChange::"+change(row)+",&vec!["+groups(row.before)+"],&vec!["+row.frames.map(id=>"Frame("+JSON.stringify(id)+".into())").join(",")+"]);").join("\n"),
"}",
].join("\n"));
execFileSync("rustc",["--edition=2024","-Awarnings",rust,"-o",binary]);
const observed=execFileSync(binary,{encoding:"utf8"}).trim().split(/\r?\n/u);
for (const [at,row] of fixtures.entries()) {
  const expected=row.accepted?"accept:"+row.groups.map(g=>[g.id,g.name,g.parentId??"_",g.frameIds.join(",")].join("|")).join(";"):row.code;
  assert.equal(observed[at],expected,row.name);
}
console.log(JSON.stringify({cases:fixtures.length,accepted:fixtures.filter(row=>row.accepted).length,refused:fixtures.filter(row=>!row.accepted).length}));

const loadModule = path => import(pathToFileURL(resolve(base,path)).href);
const [{layoutArtifactFromNativeJson}, {layoutMutationFromNativeJson}, {evaluateLayoutMutation}, {applyLayoutDiff}] = await Promise.all([
  loadModule("🚪️io/📝️text/📸️snapshot/🪪️native-json/🟦️.ts"),
  loadModule("🧬️schema/🧬️mutations/🪪️native-json/🟦️.ts"),
  loadModule("🧬️schema/🧬️mutations/⚙️evaluate/🟦️.ts"),
  loadModule("🧬️schema/🔺️diff/🧮️diff-apply-and-algebra/🟦️.ts"),
]);
let inverseChecks = 0;
for (const row of fixture.cases) {
  const before = layoutArtifactFromNativeJson(row.before);
  const mutation = layoutMutationFromNativeJson(row.mutation);
  const outcome = evaluateLayoutMutation(before,mutation);
  const after = applyLayoutDiff(before,outcome.diff);
  if (!row.accepted) {
    assert.deepEqual(outcome.messages.map(message=>message.code),[row.code],row.name);
    assert.deepEqual(after,before,row.name);
  } else {
    assert.deepEqual(after.pages[0].groups ?? [],row.groups,row.name);
    let restored = after;
    for (const step of [...outcome.inverse].reverse()) restored=applyLayoutDiff(restored,evaluateLayoutMutation(restored,step).diff);
    assert.deepEqual(restored,before,row.name);
    inverseChecks++;
  }
}
console.log(JSON.stringify({typeScriptMutations:fixture.cases.length,typeScriptInverses:inverseChecks}));
