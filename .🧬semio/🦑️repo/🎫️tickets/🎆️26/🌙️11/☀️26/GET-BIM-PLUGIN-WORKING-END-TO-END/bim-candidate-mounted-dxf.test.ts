import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {readFileSync} from "node:fs";
import {machinePathV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {lstat,mkdtemp,readFile,rename,rm,writeFile} from "node:fs/promises";
import {publishBimProofV1} from "./bim-proof-publication.mjs";
import {bimMountedDxfRunEnvironmentV1,bimMountedDxfProofBytesV1,BIM_MOUNTED_DXF_TEST_V1,publishBimMountedDxfVerifiedV1,verifyBimCandidateMountedDxfWithPortsV1,verifyBimMountedDxfTerminalV1} from "./bim-candidate-mounted-dxf.ts";
import {bimReleaseFollowupCountV1,bimReleaseToolingReviewPinV1} from "./bim-candidate-source-run.ts";
import fixture from "./bim-candidate-mounted-dxf.vectors.json";
import schema from "./bim-candidate-mounted-dxf.schema.json";
const truncate=(s:string)=>{let out="";for(const ch of s){if(Buffer.byteLength(out+ch)>200)break;out+=ch}return out};
const repoRoot=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const sha=(x:Uint8Array)=>Bun.SHA256.hash(x,"hex"),signal=()=>new AbortController().signal;
const sourcePin="a".repeat(64),sourceDigest="b".repeat(64),codePin="c".repeat(64);
const mark="BIM_MOUNTED_DXF_VERIFIED "+sourcePin+" "+sourceDigest+" "+codePin;
const begin="BIM_MOUNTED_DXF_STARTED "+sourcePin+" "+sourceDigest+" "+codePin;
const good=[begin,"running 1 test","test "+BIM_MOUNTED_DXF_TEST_V1+" ... ok","test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 0.01s",mark];
function lines(kind:string):string[]{
 const rows=[...good];
 switch(kind){
 case "zero":return [begin,"running 0 tests","test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 20 filtered out",mark];
 case "wrong":rows[2]="test some_other_test ... ok";break;
 case "duplicate":rows.splice(3,0,rows[2]!);break;
 case "ignored":rows[2]="test "+BIM_MOUNTED_DXF_TEST_V1+" ... ignored";break;
 case "failed":rows[2]="test "+BIM_MOUNTED_DXF_TEST_V1+" ... FAILED";break;
 case "missing-marker":rows.pop();break;
 case "early-marker":rows.unshift(rows.pop()!);break;
 case "duplicate-summary":rows.splice(4,0,rows[3]!);break;
 }
 return rows;
}
test("neutral terminal vectors require exactly the ordered named pass",()=>{
 expect(BIM_MOUNTED_DXF_TEST_V1).toBe("mirror::editor::bim::commands::export_sheets::tests::mounted_dxf_cancel_while_decoded_chunk_is_owned");
 expect(new Ajv2020().validate(schema,fixture)).toBe(true);
 using db=new Database(":memory:");
 for(const c of fixture.cases){
  const oracle=db.query("select ? = 'valid' as accepted").get(c.kind) as {accepted:number};
  expect(Boolean(oracle.accepted)).toBe(c.expected);
  const check=()=>verifyBimMountedDxfTerminalV1(lines(c.kind).join("\n"),sourcePin,sourceDigest,codePin);
  if(c.expected)expect(check).not.toThrow();else expect(check).toThrow();
 }
});
test("candidate receipt and terminal must remain bound through verification",async()=>{
 const code=Buffer.from("exact-code"),actualCode=sha(code),followups=Array.from({length:bimReleaseFollowupCountV1},(_,i)=>i.toString(16).repeat(64));
 const source=Buffer.from(JSON.stringify({schema:"semio.bim.candidate-source/v1",digest:sourceDigest,origin:"/origin",root:"/root",followups,sourceLayer:{reviewReceipt:bimReleaseToolingReviewPinV1,receipt:followups.at(-1)}}));
 const pin=sha(source),runId="20261230T184141688Z-21865-1ru3iz",script=join(import.meta.dirname,"bim-candidate-mounted-dxf.ts");
 const log=Buffer.from(["BIM_MOUNTED_DXF_STARTED "+pin+" "+sourceDigest+" "+actualCode,...good.slice(1,4),"BIM_MOUNTED_DXF_VERIFIED "+pin+" "+sourceDigest+" "+actualCode].join("\n"));
 const record=Buffer.from(JSON.stringify({version:1,id:runId,state:"finished",exitCode:0,command:truncate(["repo","tools","exec","--light","bun","--",script,"--worker",pin,actualCode].join(" ")),startedAtMs:10,finishedAtMs:11}));
 const proof=Buffer.from(JSON.stringify({schema:"semio.bim.mounted-dxf-test/v1",sourcePin:pin,sourceDigest,codePin:actualCode,runId,runPin:sha(record),logPin:sha(log),test:BIM_MOUNTED_DXF_TEST_V1}));
 const pointer={path:join(import.meta.dirname,"🗑️generated","dm-"+pin.slice(0,20)+".json"),pin:sha(proof)};
 let reads=0,sourceReads=0,mutateRun=false,mutateSource=false;
 const ports={source:async()=>{sourceReads++;return mutateSource&&sourceReads>1?Buffer.from("changed"):source},code:async()=>code,proof:async()=>proof,
  run:async()=>{reads++;return {record,log:mutateRun&&reads>1?Buffer.from("changed"):log}},sourceGuard:async(_source:unknown,_signal:AbortSignal,body:()=>Promise<unknown>)=>body()};
 await verifyBimCandidateMountedDxfWithPortsV1(pin,pointer,signal(),ports as never);
 const base=JSON.parse(source.toString());base.followups.splice(-2,1);const earlier=Buffer.from(JSON.stringify(base)),earlierPin=sha(earlier);
 const earlierPointer={...pointer,path:join(import.meta.dirname,"🗑️generated","dm-"+earlierPin.slice(0,20)+".json")};
 await expect(verifyBimCandidateMountedDxfWithPortsV1(earlierPin,earlierPointer,signal(),{...ports,source:async()=>earlier} as never)).rejects.toThrow("Final reviewed BIM source required");
 reads=0;sourceReads=0;mutateRun=true;await expect(verifyBimCandidateMountedDxfWithPortsV1(pin,pointer,signal(),ports as never)).rejects.toThrow("terminal changed");
 mutateRun=false;reads=0;sourceReads=0;mutateSource=true;await expect(verifyBimCandidateMountedDxfWithPortsV1(pin,pointer,signal(),ports as never)).rejects.toThrow("source receipt changed");
 const aborted=new AbortController();aborted.abort();await expect(verifyBimCandidateMountedDxfWithPortsV1(pin,pointer,aborted.signal,ports as never)).rejects.toThrow();
});
test("only verified success persists after failure or cancellation",async()=>{
 let published=false,rollbacks=0;
 const pointer={path:"/receipt",pin:"d".repeat(64)};
 const ports={verifyBefore:async()=>{},publish:async()=>{published=true;return pointer},verifyAfter:async()=>{},rollback:async()=>{published=false;rollbacks++}};
 expect(await publishBimMountedDxfVerifiedV1(signal(),ports)).toEqual(pointer);expect(published).toBe(true);
 published=false;await expect(publishBimMountedDxfVerifiedV1(signal(),{...ports,verifyBefore:async()=>{throw Error("bad")}})).rejects.toThrow();expect(published).toBe(false);
 await expect(publishBimMountedDxfVerifiedV1(signal(),{...ports,verifyAfter:async()=>{throw Error("changed")}})).rejects.toThrow();expect(published).toBe(false);expect(rollbacks).toBe(1);
 const controller=new AbortController();await expect(publishBimMountedDxfVerifiedV1(controller.signal,{...ports,publish:async()=>{published=true;controller.abort();return pointer}})).rejects.toThrow();expect(published).toBe(false);expect(rollbacks).toBe(2);
});
test("published proof bytes match the provisional proof and rollback preserves a replacement inode",async()=>{
 const root=await mkdtemp(join(import.meta.dirname,"🗑️generated","proof-")),path=join(root,"p.json"),displaced=join(root,"held");
 try{
  const bytes=bimMountedDxfProofBytesV1({schema:"test",value:1}),pointer={path,pin:sha(bytes)};let withdraw:(()=>Promise<void>)|undefined;
  const make=()=>({verifyBefore:async()=>{},publish:async()=>{withdraw=await publishBimProofV1(path,bytes,async()=>{},signal());return pointer},verifyAfter:async()=>{expect(await readFile(path)).toEqual(bytes);expect(sha(await readFile(path))).toBe(pointer.pin)},rollback:async()=>{await withdraw!()}});
  expect(await publishBimMountedDxfVerifiedV1(signal(),make())).toEqual(pointer);
  await withdraw!();expect(await exists(path)).toBe(false);
  const ports=make();
  await expect(publishBimMountedDxfVerifiedV1(signal(),{...ports,verifyAfter:async()=>{await rename(path,displaced);await writeFile(path,bytes);throw Error("replaced")}})).rejects.toThrow("replaced");
  expect(await readFile(path)).toEqual(bytes);
 }finally{await rm(root,{recursive:true,force:true})}
});
async function exists(path:string){try{await lstat(path);return true}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error}}
test("an invalid source pin produces a failed governed run and no marker",()=>{
 const script=join(import.meta.dirname,"bim-candidate-mounted-dxf.ts"),fake="0".repeat(64),code=sha(readFileSync(script));
 const args=["tools","exec","--light","bun","--",script,"--worker",fake,code];
 const env=bimMountedDxfRunEnvironmentV1({...process.env,SEMIO_LANGUAGE:"en",SEMIO_TEST_KEEP:"present"});expect(env.SEMIO_RUN_ID).toBeUndefined();expect(env.SEMIO_RUN_DIRECTORY).toBeUndefined();expect(env.SEMIO_TEST_KEEP).toBe("present");
 const child=Bun.spawnSync(["repo",...args],{cwd:repoRoot,env});
 expect(child.exitCode).not.toBe(0);
 const output=child.stdout.toString()+"\n"+child.stderr.toString(),match=/^Run ([0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+):/mu.exec(output);
 expect(match).not.toBeNull();
 const dir=machinePathV1(repoRoot,".cache/f/runs",match![1]!);
 const record=JSON.parse(readFileSync(join(dir,"run.json"),"utf8"));
 expect(record.state).toBe("failed");expect(record.exitCode).not.toBe(0);expect(record.command).toBe(truncate(["repo",...args].join(" ")));
 expect(readFileSync(join(dir,"output.log"),"utf8")).not.toContain("BIM_MOUNTED_DXF_VERIFIED ");
});

test("combined intent is authenticated in both terminal markers",()=>{
 const options={sourceIntent:"lturn-route-schedule" as const};
 const tagged=good.map(line=>line.startsWith("BIM_MOUNTED_DXF_")?line+" lturn-route-schedule":line).join("\n");
 expect(()=>verifyBimMountedDxfTerminalV1(tagged,sourcePin,sourceDigest,codePin,options)).not.toThrow();
 expect(()=>verifyBimMountedDxfTerminalV1(good.join("\n"),sourcePin,sourceDigest,codePin,options)).toThrow();
 expect(()=>verifyBimMountedDxfTerminalV1(tagged,sourcePin,sourceDigest,codePin)).toThrow();
});
