/** 🤝️ Law: the records of the owners live once in the shared `canonical` group, so the retirement treats them as one set: no unit of it is removed while a read is in flight (a running reader holds the records it took), and the set cannot starve the admission facts of the selections, because when it exceeds its share of the quota it is retired first, whatever its age.
 * @see ../../🔎️scan/🟦️.ts `unitPinnedV1`, `retireOptionalGroupsPassV1` */
import{afterAll,expect,test}from"bun:test";
import{closeSync,fstatSync,lstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,readSync,readdirSync,realpathSync,rmSync,utimesSync,writeFileSync,writeSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{recordMemberLeafV1}from"../../🟨️.mjs";
import storage from"../../../../../../../../../../🏗️build/📥️inputs/💾️storage/🧬️schema/🔣️.json"with{type:"json"};

const scan=await import(new URL("../../🔎️scan/🟦️.ts",import.meta.url).href) as typeof import("../../🔎️scan/🟦️.ts");
const roots:string[]=[],HOUR=3600000,quota=storage.definitions.OptionalQuota;
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const control=()=>({cancelled:()=>false,progress:()=>{}});
const hex=(seed:number,length:number)=>Array.from({length},(_,i)=>"0123456789abcdef"[(seed*7+i*13+(seed>>3))%16]).join("");
type Spec={group:string;leaves:readonly{name:string;bytes:number}[];ageMs:number};
function image(specs:readonly Spec[],now:number):string{
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(parent,{recursive:true});
 const root=mkdtempSync(join(realpathSync(parent),"shared-owner-"));roots.push(root);
 for(const spec of specs){const base=join(root,"inference",...(spec.group==="canonical"?[]:spec.group.split("/")));
  for(const leaf of spec.leaves){const path=join(base,leaf.name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(leaf.bytes,1));const at=(now-spec.ageMs)/1000;utimesSync(path,at,at);recordMemberLeafV1({openSync,fstatSync,readSync,writeSync,closeSync,lstatSync,readFileSync},root,path);}
  mkdirSync(join(base,"inference"),{recursive:true});writeFileSync(join(base,"inference","emoji-project-json.receipt.json"),"{}");}
 return root;
}
const files=(root:string)=>{const out:string[]=[];const walk=(at:string)=>{for(const entry of readdirSync(join(root,at),{withFileTypes:true})){const name=at?at+"/"+entry.name:entry.name;if(entry.isDirectory())walk(name);else out.push(name);}};walk("");return out.sort();};
const lease=()=>({lease:async()=>({release:()=>{}})});
const record=(index:number)=>"np/"+hex(index,24)+"-"+hex(index,12)+".json",block=(index:number)=>"np/ob/"+hex(index+101,64)+".br",admission=(index:number)=>"mr/k"+index+"-"+index+"-"+hex(index+7,16)+".pack";
const selection="selections/"+"b".repeat(64);

test("the shared owner records are not retired while a read is in flight, and are retired once none is",async()=>{
 for(const inflight of[true,false]){
  const now=Date.now(),root=image([{group:"canonical",leaves:[{name:record(1),bytes:4000},{name:block(1),bytes:3000}],ageMs:30*HOUR},{group:selection,leaves:[{name:admission(2),bytes:1000}],ageMs:30*HOUR}],now);
  const pins=Object.freeze({keys:new Set<string>(),sinceMs:undefined,groups:new Set(inflight?[selection]:[]),graceGroups:new Set<string>()});
  await scan.retireBuildGraphOptionalGroupsLruV1(root,lease(),control(),{targetBytes:0,now,pins});
  const left=files(root).filter(name=>name.startsWith("inference/np/"));
  expect(left.length>0,"in flight "+inflight).toBe(inflight);
 }
});

test("the shared owner records beyond their share of the quota are retired first, whatever their age, so the admission facts of the selections stay",async()=>{
 const share=Math.floor(storage.definitions.OptionalQuota.definitions.DefaultPolicy.const.maximumBytes*quota.definitions.OwnerRecordShare.const.basisPoints/10000),now=Date.now();
 const root=image([{group:"canonical",leaves:[{name:record(1),bytes:share+1}],ageMs:1000},{group:selection,leaves:[{name:admission(2),bytes:1000}],ageMs:30*HOUR}],now);
 const pins=Object.freeze({keys:new Set<string>(),sinceMs:undefined,groups:new Set<string>(),graceGroups:new Set<string>()});
 await scan.retireBuildGraphOptionalGroupsLruV1(root,lease(),control(),{targetBytes:storage.definitions.OptionalQuota.definitions.DefaultPolicy.const.maximumBytes-1,now:now+HOUR,pins,protectedMilliseconds:0});
 const left=files(root);
 expect(left.filter(name=>name.startsWith("inference/np/")),"records over the share are gone").toEqual([]);
 expect(left.some(name=>name.includes("inference/selections/")&&name.includes("/mr/")),"the admission facts stay").toBe(true);
});
