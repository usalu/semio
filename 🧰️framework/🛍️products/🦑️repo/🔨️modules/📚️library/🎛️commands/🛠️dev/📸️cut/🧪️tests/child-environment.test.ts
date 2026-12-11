import {test,expect} from "bun:test";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import {invocationWorkspaceRootV1} from "../../../../../../../../🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import {MACHINE_STATE_PROTOCOL_V1,machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {playgroundChildEnvironmentV1} from "../🟦️.ts";
import fixture from "./child-environment.json" with {type:"json"};

test("a cut child takes its overlay as execution root whatever root its environment inherits",()=>{
 const db=new Database(":memory:"),capabilities={workspaceRoot:fixture.original};
 try{
  for(const row of fixture.cases){
   const inherited=invocationWorkspaceRootV1(capabilities,fixture.overlay,row.environment);
   const child=playgroundChildEnvironmentV1(row.environment,fixture.overlay,fixture.original);
   const oracle=db.query("select case when ?1 in (?2,?3) then ?2 else ?4 end as root").get(row.environment.SEMIO_WORKSPACE_ROOT??"",fixture.original,fixture.original,fixture.overlay) as {root:string};
   expect(inherited,row.id).toBe(oracle.root);
   expect(child.SEMIO_WORKSPACE_ROOT,row.id).toBe(fixture.overlay);
   expect(child.REPO_ROOT,row.id).toBe(fixture.overlay);
   expect(child[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment],row.id).toBe(fixture.original);
   expect(invocationWorkspaceRootV1(capabilities,fixture.overlay,child),row.id).toBe(fixture.overlay);
  }
  expect(invocationWorkspaceRootV1(capabilities,fixture.overlay,fixture.cases[0]!.environment)).toBe(fixture.original);
 }finally{db.close();}
});

test("a cut child resolves every cache image from the original checkout, never from its overlay",()=>{
 const saved=process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment];
 try{
  process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment]=playgroundChildEnvironmentV1({},fixture.overlay,fixture.original)[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment];
  for(const partition of ["l","r","t","d","p"])expect(machinePathV1(fixture.overlay,".cache","b",partition,"fixed.dmg"),partition).toBe(join(fixture.original,".cache","b",partition,"fixed.dmg"));
  expect(machinePathV1(fixture.overlay,".cache","b","g","image.json")).toBe(join(fixture.overlay,".cache","b","g","image.json"));
 }finally{if(saved===undefined)delete process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment];else process.env[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment]=saved;}
});
