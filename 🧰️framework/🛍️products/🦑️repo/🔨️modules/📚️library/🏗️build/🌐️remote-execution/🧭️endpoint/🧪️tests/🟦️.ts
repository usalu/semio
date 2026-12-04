import authority from "./checkout-authority.json" with {type:"json"};
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fleetCacheLocalPathV1} from "../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {explainRemoteExecutionEndpointAbsenceV1,resolveRemoteExecutionEndpointV1,resolveRemoteExecutionSchedulerV1} from "../🟦️.ts";

import Ajv from "ajv";
import schema from "../../../🏃️execution/🧬️schema/🌐️remote-execution.json" with {type:"json"};
import {runRemoteExecutionCommandV1} from "../../⌨️command/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const facts=(execution?:{origin:string;port:number;protocolVersion:number})=>({version:1,group:"g1",generation:7,publishedAtMs:1,publisher:{origin:"g1-server",directory:"/var/lib/semio-remote-cache",port:6090},cache:{instance:"semio",access:"read-write",protocols:["bazel-http","nx-self-hosted"],protocolVersion:1},auth:{scheme:"semio-fleet-v1",roles:["cache-read","cache-write","submit","worker","admin"]},...execution?{execution}:{}});
const checkout=(execution?:{origin:string;port:number;protocolVersion:number},selectedExecution:string|null=null):string=>{
 const root=mkdtempSync(join(tmpdir(),"rexec-endpoint-"));scratch.push(root);
 mkdirSync(join(root,".cache","f"),{recursive:true});
 writeFileSync(fleetCacheLocalPathV1(root),JSON.stringify({version:1,fetchedAtMs:Date.now(),checkedAtMs:Date.now(),selectedEndpoint:null,candidates:[],selectedExecution,facts:facts(execution)}));
 return root;
};

test("the endpoint comes from the explicit variable first, then from the fleet facts the scheduler publishes, and is absent otherwise",()=>{
 const root=checkout({origin:"g1-server",port:8980,protocolVersion:1},"http://10.0.0.5:8980");
 expect(resolveRemoteExecutionEndpointV1({environment:{},root})).toEqual({endpoint:"http://10.0.0.5:8980",endpointFrom:"fleet-facts",protocolVersion:1,factsGeneration:7});
 expect(resolveRemoteExecutionEndpointV1({environment:{SEMIO_WORKSPACE_ROOT:root}})?.endpointFrom,"the root may come from the environment").toBe("fleet-facts");
 expect(resolveRemoteExecutionEndpointV1({environment:{SEMIO_REMOTE_EXECUTION_ENDPOINT:"grpc://h:1"},root})).toEqual({endpoint:"grpc://h:1",endpointFrom:"environment",protocolVersion:null,factsGeneration:7});
 expect(resolveRemoteExecutionEndpointV1({environment:{SEMIO_REMOTE_EXECUTION_ENDPOINT:""},root})?.endpointFrom,"an empty variable is unset").toBe("fleet-facts");
 expect(resolveRemoteExecutionEndpointV1({environment:{},root:checkout()}),"facts without a scheduler").toBeUndefined();
 expect(resolveRemoteExecutionEndpointV1({environment:{}}),"no root, no facts: a tool outside a build never reads the facts of the machine it runs on").toBeUndefined();
 expect(resolveRemoteExecutionEndpointV1({environment:{},root:join(tmpdir(),"rexec-endpoint-missing-"+process.pid)})).toBeUndefined();
});

test("the scheduler API is the explicit variable, else the endpoint host on the declared worker port (the environment ports win over the defaults)",async()=>{
 const root=checkout({origin:"g1-server",port:8980,protocolVersion:1},"http://10.0.0.5:8980");
 expect(await resolveRemoteExecutionSchedulerV1({environment:{SEMIO_REMOTE_EXECUTION_SCHEDULER:"http://s:1"},root},"http://10.0.0.5:8980")).toEqual({url:"http://s:1",schedulerFrom:"environment"});
 expect(await resolveRemoteExecutionSchedulerV1({environment:{},root},"http://10.0.0.5:8980")).toEqual({url:"http://10.0.0.5:8981",schedulerFrom:"derived"});
 expect(await resolveRemoteExecutionSchedulerV1({environment:{SEMIO_REMOTE_EXECUTION_PORTS:"7000,7001"},root},"grpc://[::1]:7000")).toEqual({url:"http://[::1]:7001",schedulerFrom:"derived"});
 expect(await resolveRemoteExecutionSchedulerV1({environment:{},root},"not a url")).toBeUndefined();
});

test("every reason why no endpoint resolves is told in English and German",()=>{
 const both=(text:string):void=>{expect(text.split(" / ").length,text).toBe(2);};
 const missing=join(tmpdir(),"rexec-endpoint-absent-"+process.pid);
 expect(explainRemoteExecutionEndpointAbsenceV1({environment:{}})).toContain("SEMIO_WORKSPACE_ROOT");
 expect(explainRemoteExecutionEndpointAbsenceV1({environment:{},root:missing})).toContain("keine lesbare Kopie");
 expect(explainRemoteExecutionEndpointAbsenceV1({environment:{},root:checkout()})).toContain("keinen Scheduler");
 const silent=explainRemoteExecutionEndpointAbsenceV1({environment:{},root:checkout({origin:"g1-server",port:8980,protocolVersion:1})});
 expect(silent).toContain("no address of g1-server answers on port 8980");expect(silent).toContain("keine Adresse von g1-server");
 for(const text of [explainRemoteExecutionEndpointAbsenceV1({environment:{}}),explainRemoteExecutionEndpointAbsenceV1({environment:{},root:missing}),silent])both(text);
});

test("an explicitly selected checkout owns its fleet endpoint even when its facts are unavailable",()=>{
 const execution={origin:"g1-server",port:8980,protocolVersion:1};
 const other=checkout(execution,"http://other:8980");
 for(const row of authority){
  const root=checkout(execution,row.state==="empty"?null:"http://selected:8980");
  const file=fleetCacheLocalPathV1(root);
  if(row.state==="missing")rmSync(file);
  if(row.state==="invalid")writeFileSync(file,"{");
  if(row.state==="expired")writeFileSync(file,JSON.stringify({version:1,fetchedAtMs:1,checkedAtMs:1,selectedEndpoint:null,candidates:[],selectedExecution:"http://selected:8980",facts:facts(execution)}));
  const environment={SEMIO_WORKSPACE_ROOT:other,SEMIO_REMOTE_EXECUTION_ENDPOINT:row.explicit??undefined};
  expect(resolveRemoteExecutionEndpointV1({root,environment})?.endpoint??null,row.state).toBe(row.expected);
 }
});

test("status leaves execution local when only the other checkout publishes a scheduler",async()=>{
 const environment={SEMIO_WORKSPACE_ROOT:checkout({origin:"g1-server",port:8980,protocolVersion:1},"http://127.0.0.1:9")};
 const root=checkout();
 rmSync(fleetCacheLocalPathV1(root));
 const result=await runRemoteExecutionCommandV1(["status"],{root,environment,signal:new AbortController().signal,
  progress:async()=>{},write:()=>{},spawnWorker:()=>{throw Error("unexpected worker");}});
 const validate=new Ajv({validateFormats:false}).compile({$ref:"#/definitions/Status",definitions:schema.definitions});
 expect(validate(result.result)).toBe(true);
 expect(result).toEqual({exitCode:0,result:{version:1,configured:false,contract:null,scheduler:null,grpc:null,server:null,token:null,resolution:null}});
});
