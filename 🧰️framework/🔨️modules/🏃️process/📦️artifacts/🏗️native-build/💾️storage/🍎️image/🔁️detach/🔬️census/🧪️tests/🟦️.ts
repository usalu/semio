import {afterAll,expect,test} from "bun:test";
import {execFileSync,spawn} from "node:child_process";
import {closeSync,mkdtempSync,openSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeImageSystemCensusV1} from "../🟦️.ts";
import {parseNativeImageHoldersV1} from "../../🟦️.ts";

const scratch=realpathSync(mkdtempSync(join(tmpdir(),"census-")));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const lsof=(path:string):number[]=>{try{return parseNativeImageHoldersV1(execFileSync("lsof",["-F","pc","--",path],{encoding:"utf8",stdio:["ignore","pipe","ignore"]})).map(row=>row.pid);}catch(error){if((error as {status?:number}).status===1)return [];throw error;}};
const file=(name:string)=>{const path=join(scratch,name);writeFileSync(path,"x");return path;};
const darwin=process.platform==="darwin"?test:test.skip;

darwin("a free file has no holder, as lsof says",()=>{
 const path=file("free.dmg");
 expect(nativeImageSystemCensusV1(path)).toEqual([]);expect(lsof(path)).toEqual([]);
},120000);

darwin("a file this process holds is named as its own, as lsof says",()=>{
 const path=file("own.dmg"),handle=openSync(path,"r");
 try{expect(nativeImageSystemCensusV1(path)).toEqual([process.pid]);expect(lsof(path)).toEqual([process.pid]);}
 finally{closeSync(handle);}
},120000);

darwin("a file another process holds is named, as lsof says, and is free again once it ended",async()=>{
 const path=file("held.dmg"),holder=spawn("sh",["-c",'exec 3<"$0"; echo held; exec sleep 100',path],{stdio:["ignore","pipe","ignore"]});
 try{
  await new Promise<void>(resolve=>holder.stdout!.once("data",()=>resolve()));
  expect(nativeImageSystemCensusV1(path)).toEqual([holder.pid!]);expect(lsof(path)).toEqual([holder.pid!]);
 }finally{const ended=new Promise(resolve=>holder.once("exit",resolve));holder.kill("SIGKILL");await ended;}
 expect(nativeImageSystemCensusV1(path)).toEqual([]);
},120000);

test("a file that is not there gives no answer, never free",()=>{
 expect(nativeImageSystemCensusV1(join(scratch,"missing.dmg"))).toBeUndefined();
});
