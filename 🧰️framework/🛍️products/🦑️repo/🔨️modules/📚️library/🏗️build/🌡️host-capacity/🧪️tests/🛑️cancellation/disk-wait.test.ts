import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import cases from "./disk-wait-cases.json" with {type:"json"};
import schema from "./disk-wait-schema.json" with {type:"json"};

test("disk wait cases follow the neutral schema",()=>expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true));
for(const row of cases.cases)test.skipIf(row.mode==="cancel"&&process.platform==="win32")(`disk wait ${row.name}`,async()=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"disk-wait-"));
 const child=Bun.spawn([process.execPath,join(import.meta.dir,"disk-wait-child.ts")],{env:{...process.env,SEMIO_DISK_WAIT_FIXTURE:directory,SEMIO_DISK_WAIT_MODE:row.mode},stdout:"pipe",stderr:"pipe"});
 try{
  if(row.mode==="cancel"){for(let n=0;n<250&&!existsSync(join(directory,"ready"))&&child.exitCode===null;n++)await sleep(20);expect(existsSync(join(directory,"ready"))).toBe(true);child.kill("SIGINT");}
  const output=await new Response(child.stdout).text();const error=await new Response(child.stderr).text();expect(await child.exited,error).toBe(0);expect(JSON.parse(output)).toEqual({result:row.result});expect(existsSync(join(directory,"started"))).toBe(false);
 }finally{if(child.exitCode===null)child.kill();await child.exited;rmSync(directory,{recursive:true,force:true});}
},10000);
