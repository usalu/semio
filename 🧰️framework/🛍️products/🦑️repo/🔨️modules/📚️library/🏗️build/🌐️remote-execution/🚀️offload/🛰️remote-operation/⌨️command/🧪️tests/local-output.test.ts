import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {runFleetRunCliV1,type RemoteRunCommandPortsV1} from "../🟦️.ts";
import {runLocalV1} from "../🏠️local/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./local-output.json" with {type:"json"};

const child=fileURLToPath(new URL("./local-output-child.ts",import.meta.url));
const policy=schema.policy;
const args=["run","--on=any","doctor"];
const base=(root:string):RemoteRunCommandPortsV1=>({
 scratch:root,registry:join(root,"registry"),progress:()=>{},
 ports:{
  replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},
  candidates:async()=>[],
  openSession:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
 },
});

test("local fallback publishes a bounded Unicode tail through wire and report paths",async()=>{
 const oracle=spawnSync("python3",[fileURLToPath(new URL("./local-output-oracle.py",import.meta.url))],{
  input:JSON.stringify({...fixture,maximumCharacters:policy.limits.maximumTailCharacters}),encoding:"utf8",
 });
 expect(oracle.status,oracle.stderr).toBe(0);
 const observed:Readonly<{stdout:string;stderr:string}>[]=JSON.parse(oracle.stdout);
 const valid=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Result"});
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-fallback-output-"));
 try{
  for(const [index,row] of fixture.cases.entries()){
   for(const wire of [true,false]){
    const lines:string[]=[],diagnostics:string[]=[];
    const env={SEMIO_LANGUAGE:"en",SEMIO_REPO_BINARY:process.execPath,...wire?{SEMIO_FLEET_RUN_WIRE:"1"}:{}};
    const code=await runFleetRunCliV1(root,args,env,line=>lines.push(line),{
     ...base(root),progress:line=>diagnostics.push(line),
     local:async(argv,input)=>{
      expect(argv).toEqual(["doctor"]);
      const captured=await runLocalV1([child,String(index)],input);
      expect(captured.truncated).toBe(row.truncated);
      return captured;
     },
    });
    const tail=observed[index]!;
    if(wire){
     expect(code).toBe(0);
     expect(lines).toHaveLength(1);
     const result=JSON.parse(lines[0]!).result;
     expect(valid(result),JSON.stringify(valid.errors)).toBe(true);
     expect(result).toMatchObject({status:row.exitCode===0?"done":"failed",exitCode:row.exitCode,tail});
    }else{
     expect(code).toBe(row.exitCode===0?0:1);
     expect(lines.join("\n")).toBe(tail.stdout.trimEnd());
     if(tail.stderr!=="")expect(diagnostics).toContain(tail.stderr.trimEnd());
     expect(diagnostics.some(line=>line.includes("Local output was truncated"))).toBe(row.truncated);
    }
   }
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("local fallback settles aborts and emits a cancellation fault",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-fallback-cancel-")),abort=new AbortController();
 try{
  const pending=runLocalV1([child,"1","hold"],{root,environment:{SEMIO_REPO_BINARY:process.execPath},signal:abort.signal});
  const timer=setTimeout(()=>abort.abort(),60);
  try{expect((await pending).exitCode).toBe(130);}finally{clearTimeout(timer);}

  const gate=new AbortController(),lines:string[]=[];
  const exit=await runFleetRunCliV1(root,args,{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},line=>lines.push(line),{
   ...base(root),signal:gate.signal,local:async()=>{gate.abort();return{exitCode:130,stdout:"unused",stderr:""};},
  });
  expect(exit).toBe(2);
  expect(lines).toHaveLength(1);
  expect(JSON.parse(lines[0]!)).toMatchObject({kind:"fault",fault:{code:"cancelled"}});
 }finally{rmSync(root,{recursive:true,force:true});}
});
