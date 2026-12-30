import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import fixture from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧪️tests/🧫️fixtures/✏️editor-catalog/🔣️.json";
import cases from "./stdio-published-fleet.cases.json";
import { verifyStdioPublishedFleet, type StdioPublishedApp } from "./stdio-published-fleet";

const db = new Database(":memory:");
db.exec("CREATE TABLE expected(id TEXT, role TEXT); CREATE TABLE apps(owner TEXT, id TEXT, role TEXT, kind TEXT); CREATE TABLE activation(owner TEXT, kind TEXT)");
const addExpected=db.prepare("INSERT INTO expected VALUES (?,?)");
const addApp=db.prepare("INSERT INTO apps VALUES (?,?,?,?)");
const addActivation=db.prepare("INSERT INTO activation VALUES (?,?)");
for(const editor of fixture.editorApps) {
  addExpected.run(editor,"editor");
  addExpected.run(editor.replace(/#editor$/u,"#viewer"),"viewer");
}
const validity=db.query(`
  SELECT NOT EXISTS(SELECT id,role FROM expected EXCEPT SELECT id,role FROM apps)
     AND NOT EXISTS(SELECT id,role FROM apps EXCEPT SELECT id,role FROM expected)
     AND NOT EXISTS(SELECT id FROM apps GROUP BY id HAVING count(*) != 1)
     AND NOT EXISTS(SELECT kind FROM apps GROUP BY kind HAVING count(DISTINCT owner) != 1)
     AND NOT EXISTS(SELECT owner,kind FROM apps EXCEPT SELECT owner,kind FROM activation)
     AND NOT EXISTS(SELECT owner,kind FROM activation EXCEPT SELECT owner,kind FROM apps)
     AND (SELECT count(DISTINCT kind) FROM apps) = ?1 AS valid
`);
for (const row of cases) {
  const grouped=new Map<string,StdioPublishedApp[]>();
  for (const editor of fixture.editorApps) {
    const artifactKind=editor.split("@")[0]!;
    if(!grouped.has(artifactKind)) grouped.set(artifactKind,[]);
    grouped.get(artifactKind)!.push({id:editor,role:"editor",dialect:{artifactKind}},
      {id:editor.replace(/#editor$/u,"#viewer"),role:"viewer",dialect:{artifactKind}});
  }
  const owners=[...grouped].map(([kind,apps])=>({pluginId:kind,activationKinds:[kind],apps}));
  const first=owners[0]!;
  if(row.change==="missing-editor") first.apps.shift();
  if(row.change==="missing-viewer") first.apps.pop();
  if(row.change==="duplicate-app") owners.push({pluginId:"duplicate",activationKinds:first.activationKinds,apps:[first.apps[0]!]});
  if(row.change==="shared-kind") owners.push({pluginId:"split",activationKinds:first.activationKinds,apps:[first.apps.pop()!]});
  if(row.change==="missing-activation") first.activationKinds=[];
  db.exec("DELETE FROM apps; DELETE FROM activation");
  for (const owner of owners) {
    for (const app of owner.apps) addApp.run(owner.pluginId,app.id,app.role,app.dialect.artifactKind);
    for (const kind of owner.activationKinds) addActivation.run(owner.pluginId,kind);
  }
  assert.equal(Boolean((validity.get(fixture.formatCount) as {valid:number}).valid),row.valid,row.name);
  if (row.valid) assert.doesNotThrow(()=>verifyStdioPublishedFleet(owners,fixture),row.name);
  else assert.throws(()=>verifyStdioPublishedFleet(owners,fixture),row.name);
}
db.close();
console.log("Six exact stdio publication cases agree with SQLite across all authored editors and formats");
