import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {snapshotDoorV1} from "../🟦️.ts";
import {readNativeRepoRecoveryPlanV1} from "../../../🚀️bootstrap/⌨️cli/🟦️.ts";
import schema from "../../../🚀️bootstrap/⌨️cli/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

test("only routed reset actions remain in the native cache recovery project",()=>{
 using sql=new Database(":memory:");
 const owner=schema.$defs.Protocol.const.reset,root=process.cwd();
 const manifest=readFileSync(join(root,owner.owner,"📋️project.json"),"utf8");
 const lookup=sql.query("select json_extract(value,'$.options.command') command from json_each(?1,'$.targets') where key=?2");
 for(const row of fixture.cases){
  const found=lookup.get(manifest,row.target) as {command:string}|null;
  expect(found?.command??null,row.target).toBe(row.profile===null?null:"repo ./📜️script.ts reset "+row.profile);
  const plan=readNativeRepoRecoveryPlanV1(root,["run",owner.project+":"+row.target]);
  expect(plan?.kind==="cache-reset"?plan.target:null,row.target).toBe(row.profile);
 }
});

test("retired image commands take ordinary source handling",async()=>{
 const root=process.cwd(),captured:string[]=[];
 const ports={capture:(async(request:{operation:readonly string[]})=>{captured.push(request.operation[1]!);return {kind:"inline"};}) as never};
 const retired=fixture.cases.filter(row=>row.profile===null).map(row=>"repo-cache-reset:"+row.target);
 for(const target of retired){
  const args=["run",target];
  expect(await snapshotDoorV1(root,["repo",...args],args,{SEMIO_SOURCE_SNAPSHOT_MODE:"digest"},undefined,ports)).toBeUndefined();
 }
 expect(captured).toEqual(retired);
});
