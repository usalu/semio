import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {dirname,join} from "node:path";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import fixtures from "../🧪️cases.json" with {type:"json"};
import law from "../🔣️.json" with {type:"json"};
import checkout from "../../../🔬️checkout-test/🧬️schema/🔣️.json" with {type:"json"};
import {nativePlacementV1,resolveWorkerNameV1,retainedPlacementV1,workerNamesTextV1,type PlacementRequestV1} from "../🟦️.ts";
import {runRemoteOperationV1} from "../../🔌️client/🟦️.ts";

const native=process.env.SEMIO_TEST_FLEET_PLACEMENT;

test("Ajv and SQLite independently check the neutral named placement decisions",async()=>{
 const ajv=new Ajv({strict:false});
 ajv.addSchema({$id:checkout.$id,definitions:{ExecutionPlatform:checkout.definitions.ExecutionPlatform}});
 const request=ajv.compile({definitions:law.definitions,$ref:"#/definitions/Request"}),result=ajv.compile({definitions:law.definitions,$ref:"#/definitions/Result"});
 const db=new Database(":memory:");
 try{
  const query=db.query(`WITH p AS (SELECT json_extract(?1,'$.kind') kind,json_extract(?1,'$.observation.state') state,json_extract(?1,'$.observation.registrations') workers,json_extract(?1,'$.ready') ready,json_extract(?1,'$.claimed') claimed)
   SELECT CASE WHEN kind='placement' THEN CASE WHEN NOT ready THEN 'worker-checkout-unavailable' WHEN claimed THEN 'worker-claimed' ELSE 'selected' END
    WHEN state='timeout' THEN 'worker-observation-timeout' WHEN state='missing' THEN 'worker-observation-missing'
    WHEN json_array_length(workers)=0 THEN 'worker-registration-missing' WHEN json_array_length(workers)>1 THEN 'worker-registration-ambiguous'
    WHEN json_array_length(workers,'$[0].os')=1 AND json_array_length(workers,'$[0].arch')=1 THEN COALESCE(
     CASE json_extract(workers,'$[0].os[0]') WHEN 'macos' THEN 'darwin' WHEN 'linux' THEN 'linux' WHEN 'windows' THEN 'win32' END || '-' ||
     CASE json_extract(workers,'$[0].arch[0]') WHEN 'arm64' THEN 'arm64' WHEN 'amd64' THEN 'x64' END,'worker-platform-invalid')
    ELSE 'worker-platform-invalid' END FROM p`);
  for(const vector of fixtures){
   expect(request(vector.request),vector.id).toBe(vector.result!==null);
   if(vector.result===null){
    if(native){const child=Bun.spawnSync([native,law.definitions.Protocol.const.argument],{stdin:Buffer.from(JSON.stringify(vector.request))});expect(child.exitCode,vector.id).toBe(2);expect(child.stdout.length).toBe(0);}
    continue;
   }
   expect(result(vector.result),vector.id).toBe(true);
   const {version:_,...wanted}=vector.result;
   const {version:_request,...body}=vector.request;
   const typed=body as PlacementRequestV1;
   expect(query.values(JSON.stringify(vector.request)),vector.id).toEqual([[wanted.platform??wanted.fault??"selected"]]);
   expect<unknown>(retainedPlacementV1(typed),vector.id).toEqual(wanted);
   if(native)expect<unknown>(await nativePlacementV1(native,typed,new AbortController().signal),vector.id).toEqual(wanted);
  }
 }finally{db.close();}
});

test.skipIf(native===undefined)("the existing remote operation uses the launcher-bound decisions before opening a session or submitting",async()=>{
 const root=dirname(import.meta.path),claim=new Set<string>(),controller=new AbortController(),phases:string[]=[];
 const named={origin:"selected",properties:[{name:"OSFamily",value:"windows"},{name:"Arch",value:"amd64"}],concurrency:1,running:0,draining:false};
 const basis={root,memoRoot:root,environment:{SEMIO_FLEET_NATIVE_READER:native!,SEMIO_TOOL_REPO:native!},signal:controller.signal,id:"leases status",arguments:{},target:{kind:"worker" as const,name:"selected"},budget:{seconds:1,memoryMegabytes:1},language:"en" as const,claim};
 const ports={fleetWorkers:async()=>({own:"requester",workers:[named]}),replica:{origin:"requester",async cut(){return {requester:{segment:1,bytes:1}};},async ready(){return{ready:true,detail:""};},digest(){return "1".repeat(64);},async namedSetup({origin,platform}:{origin:string;platform?:string},signal:AbortSignal){
   expect(signal).toBe(controller.signal);phases.push(`${origin}:${platform}`);return {ready:true,detail:"ready"};
 }},async openSession(){claim.add("selected");return {endpoint:"http://fixture",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};}};
 const raced=await runRemoteOperationV1({...basis,ports});
 expect(raced).toMatchObject({kind:"fault",fault:{code:"worker-claimed",en:expect.stringContaining("selected"),de:expect.stringContaining("selected")}});
 expect(phases).toEqual(["selected:win32-x64"]);expect(claim.has("selected")).toBe(true);
 const missing=await runRemoteOperationV1({...basis,ports:{...ports,fleetWorkers:async()=>({own:"requester",workers:[]})}});
 expect(missing).toMatchObject({kind:"fault",fault:{code:"worker-registration-missing"}});expect(phases).toHaveLength(1);
 controller.abort();
 expect(await runRemoteOperationV1({...basis,ports})).toMatchObject({kind:"fault",fault:{code:"cancelled"}});expect(phases).toHaveLength(1);
});

test("a worker may be named by its short name and the names that are valid are told when none matches, equal to an independent Python reading",()=>{
 const vectors=JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)),"..","🧪️names.json"),"utf8")) as {id:string;requested:string;known:string[];resolved:string|null}[];
 const run=spawnSync("python3",["-I",join(dirname(fileURLToPath(import.meta.url)),"..","🐍️names.py")],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as (string|null)[];
 vectors.forEach((vector,index)=>{expect(resolveWorkerNameV1(vector.requested,vector.known),vector.id).toBe(vector.resolved);expect(oracle[index],vector.id).toBe(vector.resolved);});
 expect(workerNamesTextV1(["g1-m12","g1-m03"],"en")).toBe("valid names: g1-m03, g1-m12 (a short name such as m03 is accepted when it is unique)");
 expect(workerNamesTextV1(["g1-m12","g1-m03"],"de")).toBe("gültige Namen: g1-m03, g1-m12 (ein Kurzname wie m03 wird angenommen, wenn er eindeutig ist)");
 expect(workerNamesTextV1([],"en")).toBe("");
});
