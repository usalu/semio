/** 🧷️ Tests for the settle of an attach: the verdict on every inventory equals the independent plist oracle, a lagging roster is read again by the existing bounded policy and a lasting omission is the bilingual refusal, never an identity error. */
import{afterAll,beforeAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,statSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{testPythonV1}from"../../../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{renderRepoErrorV1,isRepoErrorV1}from"../../../../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import{nativeImageInformationV1,observeNativeImageInventoryV1}from"../../../📥️information/🟦️.ts";
import{attachNativeImageV1,NativeImageAttachUnlistedErrorV1,observeNativeImageAttachedV1,requireNativeImageAttachListedV1}from"../../🟦️.ts";
import corpus from"./🔣️.json";
const policy=Object.freeze({attempts:4,backoffMilliseconds:1});
const verdict=(text:string,mounted:boolean):[string,number]=>{
 try{requireNativeImageAttachListedV1(nativeImageInformationV1(text),{image:corpus.image,root:corpus.root,mounted});}
 catch(error){if(error instanceof NativeImageAttachUnlistedErrorV1)return["torn",error.listed];throw error;}
 const rows=((nativeImageInformationV1(text).images as Record<string,unknown>[])).filter(row=>row["image-path"]===corpus.image);
 return["settled",rows.length];
};
const tool=(program:string,args:string[])=>spawnSync(program,args,{encoding:"utf8"});

test("the verdict on every inventory of the corpus equals the independent plist oracle",()=>{
 const python=testPythonV1();
 if(!python)throw Error("Python required by the attach settle oracle");
 const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(result.status).toBe(0);
 const expected=JSON.parse(result.stdout),ours=corpus.cases.map(row=>verdict(row.inventory,row.mounted));
 expect(corpus.cases.length).toBe(8);
 expect(ours).toEqual(expected);
});

test("a roster that lags behind a returned attach is read again until it lists the image, and the read count is bounded by the policy",async()=>{
 const lagging=corpus.cases[3]!.inventory,listed=corpus.cases[2]!.inventory;let reads=0;
 const text=await observeNativeImageAttachedV1(async()=>{reads++;return reads<3?lagging:listed;},{image:corpus.image,root:corpus.root,mounted:()=>true},policy);
 expect(text).toBe(listed);expect(reads).toBe(3);
});

test("the former observer that accepted every snapshot returned the torn inventory after one read, which is what the identity check then failed on",async()=>{
 let reads=0;
 const text=await observeNativeImageInventoryV1(async()=>{reads++;return corpus.cases[3]!.inventory;},(_,snapshot)=>snapshot,policy);
 expect(reads).toBe(1);expect(verdict(text,true)).toEqual(["torn",0]);
});

test("an image that the host does not show mounted settles on the first read even when the roster omits it",async()=>{
 let reads=0;
 await observeNativeImageAttachedV1(async()=>{reads++;return corpus.cases[0]!.inventory;},{image:corpus.image,root:corpus.root,mounted:()=>false},policy);
 expect(reads).toBe(1);
});

test("a lasting omission ends in the bilingual refusal that names the image, not in an identity error",async()=>{
 let reads=0;
 const error=await observeNativeImageAttachedV1(async()=>{reads++;return corpus.cases[3]!.inventory;},{image:corpus.image,root:corpus.root,mounted:()=>true},policy).then(()=>undefined,failure=>failure);
 expect(reads).toBe(policy.attempts);
 expect(isRepoErrorV1(error)).toBe(true);
 expect((error as {key:string}).key).toBe("process.nativeBuild.image-attach-unlisted");
 expect(renderRepoErrorV1(error as never,"en")).toContain(corpus.image);
 expect(renderRepoErrorV1(error as never,"de")).toContain("Kernel-Image-Inventar");
 expect(renderRepoErrorV1(error as never,"en")).not.toContain("Exact created Native physical identity required");
});

test("any other inventory fault is not mistaken for a lagging roster",async()=>{
 await expect(observeNativeImageAttachedV1(async()=>"not a plist",{image:corpus.image,root:corpus.root,mounted:()=>true},{attempts:2,backoffMilliseconds:1})).rejects.not.toBeInstanceOf(NativeImageAttachUnlistedErrorV1);
});

let root="",image="",mount="";
beforeAll(()=>{if(process.platform!=="darwin")return;root=realpathSync(mkdtempSync(join(tmpdir(),"semio-settle-")));image=join(root,"fixed.sparseimage");mount=join(root,"m");mkdirSync(mount);tool("/usr/bin/hdiutil",["create","-size","64m","-fs","APFS","-volname","settle","-type","SPARSE",join(root,"fixed")]);});
afterAll(()=>{if(root==="")return;const info=tool("/usr/bin/hdiutil",["info"]).stdout;if(info.includes(image)){const device=/\/dev\/disk[0-9]+/u.exec(info.slice(Math.max(0,info.indexOf(image)-2000),info.indexOf(image)+2000));if(device)tool("/usr/bin/hdiutil",["detach",device[0]]);}rmSync(root,{recursive:true,force:true});});

test.skipIf(process.platform!=="darwin")("a real attach settles on the real kernel inventory, which lists the mount exactly as the independent plist reader sees it",async()=>{
 const run=async(program:string,args:readonly string[])=>{const row=tool(program,[...args]);if(row.status!==0)throw Error(program+" "+args.join(" ")+": "+row.stderr);return row.stdout;};
 await attachNativeImageV1(run,mount,image);
 try{
  expect(statSync(mount).dev).not.toBe(statSync(root).dev);
  const text=await observeNativeImageAttachedV1(()=>run("/usr/bin/hdiutil",["info","-plist"]),{image,root:mount,mounted:()=>statSync(mount).dev!==statSync(root).dev},{attempts:8,backoffMilliseconds:75});
  const python=testPythonV1();
  const seen=spawnSync(python!,["-I","-c","import plistlib,sys;t=sys.stdin.buffer.read();p=plistlib.loads(t);print(sum(1 for i in p['images'] if i['image-path']==sys.argv[1] and any(e.get('mount-point')==sys.argv[2] for e in i['system-entities'])))",image,mount],{input:text,encoding:"utf8"});
  expect(seen.stdout.trim()).toBe("1");
 }finally{
  const info=nativeImageInformationV1(tool("/usr/bin/hdiutil",["info","-plist"]).stdout),row=(info.images as Record<string,unknown>[]).find(entry=>entry["image-path"]===image);
  const device=(row?.["system-entities"] as Record<string,unknown>[]|undefined)?.find(entity=>typeof entity["dev-entry"]==="string")?.["dev-entry"];
  if(typeof device==="string")tool("/usr/bin/hdiutil",["detach",device]);
 }
});
