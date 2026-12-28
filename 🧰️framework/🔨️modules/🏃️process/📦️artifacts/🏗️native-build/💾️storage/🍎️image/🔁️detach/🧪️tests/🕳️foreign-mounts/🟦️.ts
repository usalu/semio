/** 🧪️ Contract: a native holder census ignores foreign mount warnings, ends within its own limit and names what it waited for.
 * @see ./🔣️.json */
import {afterAll,expect,test} from "bun:test";
import {chmodSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createNativeImageExecRunnerV1,nativeImageCensusSilentTextV1,waitNativeImageBackingFreeV1,NATIVE_IMAGE_DETACH_POLICY_V1 as policy} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import censusSchema from "../../../../../../../🔎️holder-census/🧬️schema/🔣️.json";

const vectors=JSON.parse(readFileSync(new URL("../../../../../../../💿️image-detach/🧪️tests/🕳️foreign-mounts/🔣️.json",import.meta.url),"utf8")) as {cases:{stderr:string}[]};
const foreign=vectors.cases[0]!.stderr,own=vectors.cases[2]!.stderr;
const detach=schema.definitions.Policy.const,scratch=mkdtempSync(join(tmpdir(),"semio-census-"));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const fake=(name:string,body:string)=>{const file=join(scratch,name);writeFileSync(file,"#!/bin/sh\n"+body+"\n");chmodSync(file,0o755);return file;};
const census={acceptedStatuses:policy.backingHolderAcceptedStatuses,holderCensus:true,milliseconds:500} as const;

test.skipIf(process.platform==="win32")("an lsof that warns about an unreadable share and exits 1 reports no holder, one that cannot read the image's own mount is refused",async()=>{
 const image=join(realpathSync(scratch),"fixed.dmg");writeFileSync(image,"");
 const warns=(name:string,stderr:string)=>fake(name,"cat >&2 <<'END'\n"+stderr+"END\nexit 1");
 expect(await createNativeImageExecRunnerV1()(warns("warns",foreign),["--",image],undefined,census)).toBe("");
 await expect(createNativeImageExecRunnerV1()(warns("own",own.replaceAll("/private/tmp/x/mnt",realpathSync(scratch))),["--",image],undefined,census)).rejects.toThrow("can't stat()");
});

test("no census call passes -w: it would also silence the warning about the image's own mount, and an unreadable own mount would read as free",()=>{
 const source=(relative:string)=>readFileSync(new URL(relative,import.meta.url),"utf8");
 for(const list of Object.values(censusSchema.definitions.Policy.const.arguments))expect(list).not.toContain("-w");
 for(const file of ["../../🟦️.ts","../../../../🧹️cleanup/🎛️command/🟦️.ts","../../../../../../../💿️image-detach/🟦️.ts","../../../../../../../💿️image-detach/🦀️.rs","../../../../../../../🔎️holder-census/🟦️.ts","../../../../../../../🔎️holder-census/🦀️.rs"])expect(source(file),file).not.toMatch(/["']-w["']/u);
});

test.skipIf(process.platform==="win32")("an lsof that hangs is ended after its own limit and named",async()=>{
 const program=fake("hangs","exec sleep 30"),started=Date.now();
 await expect(createNativeImageExecRunnerV1()(program,["--","/x"],undefined,census)).rejects.toThrow(nativeImageCensusSilentTextV1(program,["--","/x"],census.milliseconds));
 expect(Date.now()-started).toBeLessThan(10000);
});

test("a wait that the caller's deadline ends names the image and the last answer in both languages",async()=>{
 let checks=0;
 const wait=waitNativeImageBackingFreeV1({image:"/x/fixed.dmg",check:()=>{if(++checks>2)throw new Error("deadline");},port:{held:async()=>true,now:()=>checks*1000,sleep:async()=>{},diagnostic:()=>"lsof did not answer"}});
 const message=await wait.then(()=>"",error=>(error as Error).message);
 for(const part of ["deadline","/x/fixed.dmg","unused","frei","lsof did not answer"])expect(message).toContain(part);
});
