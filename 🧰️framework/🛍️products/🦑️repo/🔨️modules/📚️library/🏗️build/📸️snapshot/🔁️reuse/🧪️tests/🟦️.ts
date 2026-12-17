import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readSnapshotPolicyV1,snapshotCaptureV1,snapshotRunV1,type SnapshotReceiptV1} from "../../🟦️.ts";
import {SnapshotRefusalV1} from "../../🎯️source/🟦️.ts";
import texts from "../../📖️texts/🔣️.json" with {type:"json"};
import {snapshotTestRepoV1} from "../../🧪️tests/🚪️gate/🟦️.ts";
import {snapshotReuseKeyV1,snapshotReuseTakeV1,snapshotReuseWriteV1,type SnapshotRetainV1} from "../🟦️.ts";
import fixture from "../../🎯️source/🧪️tests/🔣️.json" with {type:"json"};

const limits=readSnapshotPolicyV1(),task="@x/play:build",key=snapshotReuseKeyV1(task,[]);
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-reuse-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const live=(directory:string)=>{const root=join(directory,"live");write(root,"🧰️framework/a/x.ts","export const x=1;\n");write(root,"package.json","{}");return root;};
const ports=(directory:string,extra:Record<string,unknown>={})=>({repoCommand:snapshotTestRepoV1,base:join(directory,"base"),heavyMembers:[],link:async()=>{},sleep:async()=>{},...extra});
const capture=async(directory:string,root:string,lane:string):Promise<SnapshotReceiptV1>=>{const receipt=await snapshotCaptureV1({root,lane},ports(directory));write(join(directory,"base"),lane+".receipt.json",JSON.stringify(receipt));return receipt;};
const retain=(pin?:string,explicit=true):SnapshotRetainV1=>({key,task,roots:[],explicit,...pin===undefined?{}:{pin}});
const fragment=(name:keyof typeof texts.messages,language:"en"|"de")=>texts.messages[name][language].split("{")[0]!.trim();

test("a recorded snapshot is leased again only while its lane still holds exactly that digest",scratch(async directory=>{
 const base=join(directory,"base"),root=live(directory);
 expect(await snapshotReuseTakeV1(base,retain("last"),"root",limits)).toMatchObject({kind:"refused",reason:"none"});
 const first=await capture(directory,root,"source-1");
 snapshotReuseWriteV1(base,key,{version:1,task,roots:[],digest:first.digest,lane:"source-1"});
 expect(await snapshotReuseTakeV1(base,retain(fixture.reuse.unknownDigest),"root",limits)).toMatchObject({kind:"refused",reason:"other",values:{recorded:first.digest}});
 const held=await snapshotReuseTakeV1(base,retain(first.digest),"root",limits);
 expect(held).toMatchObject({kind:"reused",lane:"source-1",receipt:{digest:first.digest}});
 expect(await snapshotReuseTakeV1(base,retain("last"),"root",limits)).toMatchObject({kind:"refused",reason:"busy",values:{lane:"source-1"}});
 if(held.kind==="reused")held.release();
 expect(await snapshotReuseTakeV1(base,retain("last"),"digest",limits)).toMatchObject({kind:"refused",reason:"moved"});
 const again=await snapshotReuseTakeV1(base,retain("last"),"root",limits);
 expect(again.kind).toBe("reused");if(again.kind==="reused")again.release();
 write(root,"🧰️framework/a/x.ts","export const x=2;\n");
 const second=await capture(directory,root,"source-1");
 expect(second.digest).not.toBe(first.digest);
 expect(await snapshotReuseTakeV1(base,retain("last"),"root",limits)).toMatchObject({kind:"refused",reason:"moved",values:{digest:first.digest}});
 snapshotReuseWriteV1(base,key,{version:1,task,roots:[],digest:second.digest,lane:"source-1"});
 rmSync(join(base,"source-1."+limits.storage.manifestFile));
 expect(await snapshotReuseTakeV1(base,retain("last"),"root",limits)).toMatchObject({kind:"refused",reason:"moved"});
}));

test("cancelled verification releases the retained lane for the next exact retry",scratch(async directory=>{
 const base=join(directory,"base"),root=live(directory),lane="source-1";
 const first=await capture(directory,root,lane);
 snapshotReuseWriteV1(base,key,{version:1,task,roots:[],digest:first.digest,lane});
 const cancellation=AbortSignal.abort(new Error(fixture.reuse.cancelledVerification));
 await expect(snapshotReuseTakeV1(base,retain(first.digest),"root",limits,cancellation)).rejects.toThrow(fixture.reuse.cancelledVerification);
 expect(existsSync(join(base,lane+limits.storage.lockSuffix))).toBe(false);
 const retry=await snapshotReuseTakeV1(base,retain(first.digest),"root",limits);
 try{expect(retry).toMatchObject({kind:"reused",receipt:{digest:first.digest}});}
 finally{if(retry.kind==="reused")retry.release();}
}));

test("a run records its snapshot, a typed pin reuses it without capturing and refuses what it cannot, an automatic pin recaptures instead",scratch(async directory=>{
 const root=live(directory),entry=join(root,"door.mjs"),notices:string[]=[],base=join(directory,"base");
 write(root,"door.mjs","process.exit(0);");
 const request=(pin?:string,explicit=true)=>({root,cwd:root,operation:["typecheck"],mode:"root" as const,entry,arguments:[],environment:{SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,lane:"source-2",retain:retain(pin,explicit)});
 const options=()=>ports(directory,{notice:(line:string)=>notices.push(line)});
 await expect(snapshotRunV1(request("last"),options())).rejects.toThrow(SnapshotRefusalV1);
 await expect(snapshotRunV1(request("last"),options())).rejects.toThrow(fragment("pin.refused","en"));
 expect(existsSync(join(base,"source-2.lock"))).toBe(false);
 const first=await snapshotRunV1(request(),options());
 expect(first.kind).toBe("spawned");
 expect(notices.some(line=>line.includes(fragment("pin.recorded","en")))).toBe(true);
 write(root,"🧰️framework/a/x.ts","export const x=3;\n");
 notices.length=0;
 const retry=await snapshotRunV1(request("last"),options());
 expect(retry.kind==="spawned"&&first.kind==="spawned"&&retry.receipt.digest===first.receipt.digest).toBe(true);
 expect(notices.some(line=>line.includes(fragment("pin.reused","en")))).toBe(true);
 expect(notices.some(line=>line.includes("Capturing"))).toBe(false);
 const held=await snapshotReuseTakeV1(base,retain("last"),"root",limits);
 expect(held.kind).toBe("reused");
 notices.length=0;
 const automatic=await snapshotRunV1(request("last",false),options());
 expect(notices.some(line=>line.includes(fragment("pin.recapture","en")))).toBe(true);
 expect(automatic.kind==="spawned"&&first.kind==="spawned"&&automatic.receipt.digest!==first.receipt.digest).toBe(true);
 if(held.kind==="reused")held.release();
 const recaptured=await snapshotRunV1(request(),options());
 expect(recaptured.kind==="spawned"&&automatic.kind==="spawned"&&recaptured.receipt.digest===automatic.receipt.digest).toBe(true);
}));
