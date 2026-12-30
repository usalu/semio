import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {casObjectPathV1} from "../../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {casPackedPathV1} from "../../../../../../🏗️build/🗄️cas/🗜️packed/🟦️.ts";
import {packedBytesV1} from "../../../../../../🏗️build/🗄️cas/🗜️packed/🧪️tests/🧰️pack.ts";
import {lookupUnitV1,openObjectBlobV1,publishUnitV1,restoreUnitV1} from "../../🟦️.ts";

/** 🗜️ Contract: a unit whose objects lie packed in the host store is looked up, restored into another lane byte for byte with the compiler's messages, and streamed to an upload exactly like one whose objects lie raw; without its objects it is a miss.
 * @see ../../../../../../🏗️build/🗄️cas/🗜️packed/🧬️schema/🔣️.json */
const made:string[]=[],directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),"packed-"+label+"-"));made.push(path);return path;};
afterAll(()=>{for(const path of made)rmSync(path,{recursive:true,force:true});});
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

test("a unit with packed objects is served like one with raw objects",async()=>{
 const cas=directory("cas"),root=directory("root"),out=directory("out"),lane=directory("lane"),previous=process.env.SEMIO_CAS_ROOT;process.env.SEMIO_CAS_ROOT=cas;
 try{
  const outputs=Object.entries(fixture.sizes).map(([extension,size])=>{const path=join(out,fixture.crate+extension);writeFileSync(path,Buffer.alloc(size,"unit "+extension));return path;});
  const source=join(out,fixture.crate+".rs"),listing=join(out,fixture.crate+".d");writeFileSync(source,"");writeFileSync(listing,`${listing}: ${source}\n`);
  const key="d".repeat(64),entry=publishUnitV1(root,{key,crate:fixture.crate,cwd:out,outDir:out,laneRoot:undefined,outputs:[...outputs,listing],stdout:"",stderr:fixture.stderr,stampDirectory:undefined})!;
  const objects=entry.outputs.slice(0,outputs.length);
  for(const row of objects){const raw=casObjectPathV1(cas,row.sha256),packed=packedBytesV1(readFileSync(raw));writeFileSync(casPackedPathV1(raw),packed);chmodSync(raw,0o644);rmSync(raw);expect(packed.byteLength).toBeLessThan(row.bytes);}
  const context={cwd:out,laneRoot:undefined,environment:{},stampDirectory:undefined},found=lookupUnitV1(root,key,context)!;
  expect(found.outputs).toEqual(entry.outputs);
  const target=join(lane,"out");mkdirSync(target);
  expect(restoreUnitV1(root,found,{outDir:target,laneRoot:undefined,stampDirectory:undefined}).stderr).toBe(fixture.stderr);
  for(const [index,path] of outputs.entries()){const restored=join(target,entry.outputs[index]!.name);expect(sha(readFileSync(restored))).toBe(sha(readFileSync(path)));expect(statSync(restored).mode&0o777).toBe(0o644);}
  for(const row of objects)expect(sha(new Uint8Array(await (await openObjectBlobV1(root,row.sha256,cas))!.arrayBuffer()))).toBe(row.sha256);
  for(const row of objects)rmSync(casPackedPathV1(casObjectPathV1(cas,row.sha256)),{force:true});
  expect(lookupUnitV1(root,key,context)).toBeUndefined();
  expect(existsSync(casObjectPathV1(cas,objects[0]!.sha256))).toBe(false);
 }finally{if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;}
});
