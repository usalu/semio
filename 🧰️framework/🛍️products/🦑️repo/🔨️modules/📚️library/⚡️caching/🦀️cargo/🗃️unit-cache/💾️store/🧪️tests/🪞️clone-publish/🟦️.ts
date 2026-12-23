import {afterAll,expect,test} from "bun:test";
import {execFileSync} from "node:child_process";
import {randomBytes} from "node:crypto";
import {mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {casObjectPathV1} from "../../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {publishUnitV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 🪞️ Contract: publishing a unit shares the blocks of its outputs with the lane where the volume makes clones, keeps the digests and leaves bytes, mode and modification time of the lane files as the compiler wrote them; the object itself is as young as its publication, because the collector sweeps old temporaries and protects young objects by their modification time.
 * @see ./🐍️.py */
const made:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),"clone-"+label+"-"));made.push(path);return path;};
afterAll(()=>{for(const path of made)rmSync(path,{recursive:true,force:true});});
type Facts={sha256:string;cloneId:string|null;inode:string;mode:number;mtimeNs:string};
const facts=(paths:readonly string[]):Facts[]=>JSON.parse(execFileSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),...paths],{encoding:"utf8"}));

test("a published unit output is a clone of the lane file",()=>{
 const cas=directory("cas"),root=directory("root"),out=directory("out"),previous=process.env.SEMIO_CAS_ROOT;process.env.SEMIO_CAS_ROOT=cas;
 try{
  const outputs=Object.entries(fixture.sizes).map(([extension,size])=>{const path=join(out,fixture.crate+extension);writeFileSync(path,randomBytes(size));utimesSync(path,fixture.laneFileSeconds,fixture.laneFileSeconds);return path;});
  const source=join(out,fixture.crate+".rs"),listing=join(out,fixture.crate+".d");writeFileSync(source,"");writeFileSync(listing,`${listing}: ${source}\n`);
  const before=facts(outputs),startedMs=Date.now()-2000,entry=publishUnitV1(root,{key:"c".repeat(64),crate:fixture.crate,cwd:out,outDir:out,laneRoot:undefined,outputs:[...outputs,listing],stdout:"",stderr:"",stampDirectory:undefined})!;
  expect(facts(outputs)).toEqual(before);
  const objects=facts(entry.outputs.slice(0,outputs.length).map(row=>casObjectPathV1(cas,row.sha256)));
  expect(objects.map(row=>row.sha256)).toEqual(before.map(row=>row.sha256));
  expect(entry.outputs.slice(0,outputs.length).map(row=>[row.sha256,row.bytes])).toEqual(Object.values(fixture.sizes).map((size,index)=>[before[index]!.sha256,size]));
  for(const [index,object] of objects.entries()){
   expect(Number(BigInt(object.mtimeNs)/1000000n)).toBeGreaterThan(startedMs);
   expect(object.inode).not.toBe(before[index]!.inode);
   if(process.platform!=="win32")expect(object.mode).toBe(0o444);
   if(process.platform==="darwin")expect(object.cloneId).toBe(before[index]!.cloneId);
  }
 }finally{if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;}
});
