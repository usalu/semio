import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {join} from "node:path";
import {componentPassPlanV1} from "../../../../../⚡️caching/🦀️cargo/🟦️.ts";
import {planCargoProfilePolicyV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 🧩 Verifies homogeneous Cargo passes and preservation of each selected manifest. */
test("selects homogeneous component profiles without losing or duplicating packages", () => {
 const root = import.meta.dir, selected = new Set(fixture.selected);
 const workspaces = fixture.workspaces.map(({root: owner, packages}) => ({
  manifest:join(root,owner,"Cargo.toml"),
  packages:Object.keys(packages),
  manifests:Object.fromEntries(Object.keys(packages).map(name=>[name,join(root,owner,name,"Cargo.toml")])),
  pluginIds:packages as Readonly<Record<string,string>>,
 }));
 const database = new Database(":memory:");
 try {
  database.exec("create table selected(name text primary key, manifest text not null)");
  const insert = database.query("insert into selected values (?, ?)");
  for (const workspace of workspaces) {
   for (const name of workspace.packages) {
    if (selected.has(workspace.pluginIds[name]!)) insert.run(name,workspace.manifests[name]!);
   }
  }
  for (const mode of ["release","prototype"] as const) {
   const {passes} = componentPassPlanV1(root,selected,mode,workspaces);
   const fromPlan = passes.flatMap(pass=>pass.packages).sort((a,b)=>a.name.localeCompare(b.name));
   expect(fromPlan).toEqual(database.query("select name, manifest from selected order by name").all());
   expect(passes.map(pass=>{
    const packages = pass.packages.map(row=>row.name);
    const policy = planCargoProfilePolicyV1({
     version:1,mode,target:pass.target,producer:"wasm-component",operation:"build",compositions:packages,
    },{owner:"🌎️hub/Cargo.toml",kind:"repository"});
    return {id:pass.id,lto:policy.target.lto,packages};
   })).toEqual(fixture.modes[mode]);
  }
 } finally { database.close(); }
});
