import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {nxSourceLaunchV1} from "../🟦️.ts";

test("Nx source launch follows the issued root and keeps the machine namespace",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");
 try{expect(validate(cases)).toBe(true);for(const row of cases){
  const oracle=db.query<{accepted:number},[string]>("select case when json_extract(?1,'$.machine') = json_extract(?1,'$.source') or (json_extract(?1,'$.graph') and not json_extract(?1,'$.watch')) then 1 else 0 end accepted").get(JSON.stringify(row))!;
  expect(Boolean(oracle.accepted),row.id).toBe(row.accepted);
  if(!row.accepted){expect(()=>nxSourceLaunchV1(row.machine,row.source,row.graph,row.watch,{SEMIO_WORKSPACE_ROOT:"/hostile"})).toThrow();continue;}
  const result=nxSourceLaunchV1(row.machine,row.source,row.graph,row.watch,{SEMIO_WORKSPACE_ROOT:"/hostile",NX_WORKSPACE_ROOT_PATH:"/hostile",KEEP:"yes"});
  expect(result).toEqual({cwd:row.source,watchedRoot:row.source,environment:{SEMIO_WORKSPACE_ROOT:row.source,NX_WORKSPACE_ROOT:row.source,NX_WORKSPACE_ROOT_PATH:row.source,KEEP:"yes",...(row.source!==row.machine?{NX_DAEMON:"false"}:{})}});
 }}finally{db.close();}
});

test("a held launch executes its child from the held source",async()=>{
 const {mkdtempSync,mkdirSync,rmSync,realpathSync}=await import("node:fs"),{join}=await import("node:path"),base=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!base)throw Error("Original generated test output directory required");
 const directory=mkdtempSync(join(base,"nx-source-")),machine=join(directory,"live"),source=join(directory,"held");
 try{mkdirSync(machine);mkdirSync(source);const launch=nxSourceLaunchV1(machine,source,true,false,process.env),child=Bun.spawnSync([process.execPath,"-e","process.stdout.write(JSON.stringify([process.cwd(),process.env.SEMIO_WORKSPACE_ROOT,process.env.NX_WORKSPACE_ROOT_PATH]))"],{cwd:launch.cwd,env:launch.environment,stdout:"pipe",stderr:"pipe"});
  expect(child.exitCode).toBe(0);const [cwd,workspace,nx]=JSON.parse(child.stdout.toString()) as string[];expect(realpathSync(cwd!)).toBe(realpathSync(source));expect([workspace,nx]).toEqual([source,source]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
