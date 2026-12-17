/** 🩺️ Stage traces are opt-in, bounded, and do not enter compiler or cache environments. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "../🔣️.json" with {type:"json"};
import {createUnitStageTraceV1} from "../🟦️.ts";

test("stage traces expose only an allowed stage and a bare crate",()=>{
 const db=new Database(":memory:");try{
  for(const row of fixture.cases){
   const oracle=db.query("select case when substr(?,1,1) = '/' then '[unit-stage] ' || case when ? glob '*[^A-Za-z0-9_]*' or ? = '' then 'unknown' else ? end || ' ' || ? || char(10) else '' end as value").get(row.path,row.crate,row.crate,row.crate,row.stage) as {value:string};
   const lines:string[]=[],environment={SEMIO_UNIT_CACHE_STAGE_TRACE:row.path,KEEP:"yes"},trace=createUnitStageTraceV1(environment,["rustc","--crate-name",row.crate],(_path,line)=>lines.push(line));
   expect(oracle.value).toBe(row.output);trace.emit(row.stage);expect(lines.join("")).toBe(row.output);expect(trace.environment).toEqual({KEEP:"yes"});expect(environment.SEMIO_UNIT_CACHE_STAGE_TRACE).toBe(row.path);
  }
 }finally{db.close();}
});


test("only an existing physical regular trace file is appended",()=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-")),file=join(directory,"trace"),link=join(directory,"link");
 try{
  writeFileSync(file,"",{mode:0o600});const argv=["rustc","--crate-name","crate_a"],trace=createUnitStageTraceV1({SEMIO_UNIT_CACHE_STAGE_TRACE:file},argv);
  trace.emit("entry");trace.emit("not-a-stage");expect(readFileSync(file,"utf8")).toBe("[unit-stage] crate_a entry\n");
  createUnitStageTraceV1({SEMIO_UNIT_CACHE_STAGE_TRACE:join(directory,"missing")},argv).emit("entry");
  if(process.platform!=="win32"){symlinkSync(file,link);createUnitStageTraceV1({SEMIO_UNIT_CACHE_STAGE_TRACE:link},argv).emit("entry");expect(readFileSync(file,"utf8")).toBe("[unit-stage] crate_a entry\n");}
 }finally{rmSync(directory,{recursive:true,force:true});}
});


test("the actual wrapper traces its child startup without exporting the trace path",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-main-")),file=join(directory,"trace");
 try{
  writeFileSync(file,"",{mode:0o600});const {wrapRustcV1}=await import("../../📜️script.ts");
  const status=await wrapRustcV1(["rustc","--crate-name","fixture_crate"],{...process.env,SEMIO_UNIT_CACHE_ROOT:undefined,SEMIO_UNIT_CACHE_STAGE_TRACE:file,SEMIO_UNIT_CACHE_INNER:JSON.stringify([process.execPath,"-e","if(process.env.SEMIO_UNIT_CACHE_STAGE_TRACE)process.exit(42)","--"])},process.cwd());
  expect(status).toBe(0);expect(readFileSync(file,"utf8").split("\n").filter(Boolean)).toEqual(["[unit-stage] fixture_crate entry","[unit-stage] fixture_crate settings","[unit-stage] fixture_crate jobserver","[unit-stage] fixture_crate spawn"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
