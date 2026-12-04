import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {wrapRustcV1} from "../../📜️script.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const compiler=String.raw`const fs=require("node:fs");if(process.argv.includes("--print"))process.exit(0);if(process.argv.includes("-vV")){console.log("rustc 1.0.0\nhost: test-host");process.exit(0)}fs.writeFileSync(process.env.ARGS_FILE,JSON.stringify(process.argv.slice(1)));if(process.env.STALL_MARKER&&!fs.existsSync(process.env.STALL_MARKER)){fs.writeFileSync(process.env.STALL_MARKER,"1");setInterval(()=>{},1<<30)}else if(process.env.FAILURE_SIGNAL)process.kill(process.pid,process.env.FAILURE_SIGNAL);else process.exit(Number(process.env.FAILURE_STATUS));`;
const ajv=new Ajv({strict:true});ajv.addSchema(schema);
const validate=ajv.getSchema(schema.$id+"#/definitions/Event")!;

test("a failed local compiler reports its effective threads, exit status and any observed peak without publishing",async()=>{
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!parent)throw Error("SEMIO_TEST_ARTIFACT_DIR required");
 const root=mkdtempSync(join(parent,"unit-failure-")),prior=process.env.SEMIO_CAS_ROOT;
 try{
  for(const row of fixture.cases){
   if(("signal" in row || "stallFirst" in row) && process.platform==="win32")continue;
   const cwd=join(root,row.id),cache=join(cwd,"cache"),out=join(cwd,"out"),argsFile=join(cwd,"args.json");mkdirSync(out,{recursive:true});writeFileSync(join(cwd,"lib.rs"),"pub fn answer() -> u32 { 42 }\n");
   process.env.SEMIO_CAS_ROOT=join(cwd,"cas");
   const environment={...process.env,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"test",SEMIO_UNIT_CACHE_LANE_ROOT:undefined,SEMIO_UNIT_CACHE_WORKSPACE_ROOT:cwd,SEMIO_UNIT_CACHE_INNER:JSON.stringify([process.execPath,"-e",compiler,"--"]),SEMIO_UNIT_CACHE_TOOLCHAIN:"fake-compiler",SEMIO_OFFLOAD:"never",SEMIO_REMOTE_CACHE_ENDPOINT:undefined,SEMIO_UNIT_CACHE_SLOTS:"0",CARGO_MANIFEST_DIR:cwd,CARGO_PKG_NAME:row.id,CARGO_PKG_VERSION:"0.1.0",PWD:cwd,ARGS_FILE:argsFile,FAILURE_STATUS:String(row.exit),FAILURE_SIGNAL:"signal" in row?row.signal:undefined,STALL_MARKER:"stallFirst" in row?join(cwd,"stall"):undefined,SEMIO_UNIT_CACHE_STALL_MILLISECONDS:"stallFirst" in row?"600":"0"};
   const args=["--crate-name","fake_unit","--crate-type","lib","--emit=dep-info,link","--json=artifacts","--out-dir",out,"-Z","threads="+row.threads,"lib.rs"];
   const status=await wrapRustcV1(args,environment,cwd);
   expect(status).toBe(row.exit);
   const events=readFileSync(join(cache,"x","test.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line));
   const failure=events.find(event=>event.kind==="failed");expect(failure).toBeDefined();expect(validate(failure)).toBe(true);
   const passed=JSON.parse(readFileSync(argsFile,"utf8")) as string[];
   const effective=passed.filter((part,index)=>index>0&&passed[index-1]==="-Z"&&part.startsWith("threads=")).at(-1)?.slice(8);
   expect(failure.reason).toBe("status:"+row.exit+(effective===undefined?"":" threads:"+effective));
   if(failure.peakRssBytes!==undefined)expect(failure.peakRssBytes).toBeGreaterThan(0);
   expect(events.some(event=>event.kind==="miss"||event.kind==="publish")).toBe(false);
   const db=new Database(":memory:");try{const oracle=db.query("select json_extract(?, '$.reason') as reason").get(JSON.stringify(failure)) as {reason:string};expect(oracle.reason).toBe(failure.reason);}finally{db.close();}
  }
 }finally{if(prior===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=prior;rmSync(root,{recursive:true,force:true});}
},30000);
