import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {join} from "node:path";
import {componentPassPlanV1} from "../../../../../⚡️caching/🦀️cargo/🟦️.ts";
import {planCargoProfilePolicyV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("CAD extension passes select lean for each prototype and release composition",()=>{
 const root=import.meta.dir,names=fixture.cadExtensions,db=new Database(":memory:");try{for(const [index,name] of names.entries()){const manifest=join(root,"extension"+index,"Cargo.toml"),workspace={manifest,packages:[name],manifests:{[name]:manifest},pluginIds:{[name]:name}};for(const mode of ["prototype","release"] as const){const pass=componentPassPlanV1(root,new Set([name]),mode,[workspace]).passes;const oracle=db.query("select 'off' as lto").get() as {lto:string};expect(pass).toHaveLength(1);expect(planCargoProfilePolicyV1({version:1,mode,target:pass[0]!.target,producer:"wasm-component",operation:"build",compositions:pass[0]!.packages.map(row=>row.name)},{owner:"🌎️hub/Cargo.toml",kind:"repository"}).target.lto,name+" "+mode).toBe(oracle.lto);}}}finally{db.close();}
});

/** 🧩 Verifies homogeneous Cargo passes and preservation of each selected manifest. */
test("selects homogeneous component profiles without losing or duplicating packages", () => {
 const root = import.meta.dir, selected = new Set(fixture.selected);
 const workspaces = fixture.workspaces.map(({root: owner, packages}) => {
  const entries = Object.entries(packages).map(([name,plugin]) => {
   if (typeof plugin !== "string") throw Error(`Invalid fixture plugin for ${name}`);
   return [name,plugin] as const;
  });
  return {
   manifest:join(root,owner,"Cargo.toml"),
   packages:entries.map(([name])=>name),
   manifests:Object.fromEntries(entries.map(([name])=>[name,join(root,owner,name,"Cargo.toml")])),
   pluginIds:Object.fromEntries(entries),
  };
 });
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
   expect(fromPlan).toEqual(database.query<{name:string;manifest:string}, []>("select name, manifest from selected order by name").all());
   const actual: {id:string;lto:string|false;packages:string[]}[] = passes.map(pass=>{
    const packages = pass.packages.map(row=>row.name);
    const policy = planCargoProfilePolicyV1({
     version:1,mode,target:pass.target,producer:"wasm-component",operation:"build",compositions:packages,
    },{owner:"🌎️hub/Cargo.toml",kind:"repository"});
    return {id:pass.id,lto:policy.target.lto,packages};
   });
   expect(actual).toEqual(fixture.modes[mode]);
  }
 } finally { database.close(); }
});
