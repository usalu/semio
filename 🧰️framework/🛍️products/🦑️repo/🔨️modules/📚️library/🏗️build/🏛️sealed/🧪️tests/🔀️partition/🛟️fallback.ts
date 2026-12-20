import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import quarantineCases from "./quarantine.json";
import {partitionGroupV1,partitionGroupDigestV1,partitionUsableV1,withPartitionStoreV1,acquirePartitionGroupV1,quarantineOwnedPartitionV1,readPartitionPinV1,releasePartitionPinV1} from "../../🔀️partition/📌️retention/🟦️.ts";
import {sealedEntryOfV1,sealedHashV1,sealedPolicyV1,writeSealedFileV1} from "../../🟦️.ts";
import {mkdtempSync,rmSync,writeFileSync,readFileSync,readdirSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const world=()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fallback-")),policy={...sealedPolicyV1,quietMilliseconds:0};
 const install=(name:string,label:string)=>{const entry=sealedEntryOfV1(root,name,policy),text=JSON.stringify({version:1,root,entry:name,files:[{label}]}),loader="loader",digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:Number(label.charCodeAt(0)),previous:[]},tree={files:[["shared","a".repeat(64),"stamp"]],directories:[],listings:[],absent:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:2,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree}));writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;};
 return {root,policy,install};
};
test("an authenticated candidate is admitted when Bun SQLite finds no quarantine row",()=>{
 const{root,policy,install}=world();
 try{const candidate=partitionGroupV1(install("door","a"),[install("kernel","a")]);expect(partitionUsableV1(root,candidate,policy)).toBe(true);
  withPartitionStoreV1(root,policy,db=>{expect(db.query<{count:number},[]>("SELECT COUNT(*) AS count FROM quarantined").get()?.count).toBe(0);expect(db.query<{digest:string},[string]>("SELECT digest FROM quarantined WHERE digest=?").get("unlisted")).toBeNull();});
  const admitted=acquirePartitionGroupV1(root,"door",["kernel"],candidate,policy);expect(admitted.committed).toBe(true);expect(admitted.group).toEqual(candidate);expect(readPartitionPinV1(root,admitted.token,policy)).toEqual(candidate);releasePartitionPinV1(root,admitted.token,policy);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("a command whose kernel set has no sealed group yet and whose promotion failed runs the last coherent group that covers its kernels",()=>{
 const{root,policy,install}=world();
 try{
  const door=install("door","a"),one=install("one","a"),two=install("two","a"),old=acquirePartitionGroupV1(root,"door",["one","two"],partitionGroupV1(door,[one,two]),policy);
  expect(old.committed).toBe(true);releasePartitionPinV1(root,old.token,policy);
  const covered=acquirePartitionGroupV1(root,"door",["one"],undefined,policy);
  expect(covered.committed).toBe(false);expect(covered.missing).toEqual([]);expect(covered.group.kernels.map(value=>value.entry)).toEqual(["one","two"]);releasePartitionPinV1(root,covered.token,policy);
  const degraded=acquirePartitionGroupV1(root,"door",["one","two","three"],undefined,policy);
  expect(degraded.committed).toBe(false);expect(degraded.missing).toEqual(["three"]);expect(degraded.group.door.digest).toBe(door.digest);
  expect(()=>acquirePartitionGroupV1(root,"another",["one"],undefined,policy)).toThrow("no-usable-partition-group-named");
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("an earlier group is the fallback when the current group of the same kernels no longer loads",()=>{
 const{root,policy,install}=world();
 try{
  const doorA=install("door","a"),kernelA=install("kernel","a"),first=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(doorA,[kernelA]),policy);
  releasePartitionPinV1(root,first.token,policy);
  const doorB=install("door","b"),kernelB=install("kernel","b"),second=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(doorB,[kernelB]),policy);
  releasePartitionPinV1(root,second.token,policy);
  writeSealedFileV1(sealedEntryOfV1(root,"door",policy).snapshot(doorB.digest),"");
  const kept=acquirePartitionGroupV1(root,"door",["kernel"],undefined,policy);
  expect(kept.group.door.digest).toBe(doorA.digest);expect(kept.committed).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("a partition store a crash left zero-length is set aside and rebuilt instead of trusted",()=>{
 const{root,policy,install}=world();
 try{
  const door=install("door","a"),kernel=install("kernel","a"),first=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(door,[kernel]),policy);
  releasePartitionPinV1(root,first.token,policy);
  const directory=join(root,...policy.cacheDirectory.split("/"));writeFileSync(join(directory,"partition.sqlite"),"garbage that is not a database ".repeat(40));
  const rebuilt=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(door,[kernel]),policy);
  expect(rebuilt.committed).toBe(true);expect(readdirSync(directory).some(name=>name.startsWith("partition.sqlite.corrupt-"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a failed owned door group is excluded from new admissions while its active pin and unrelated groups remain",()=>{
 const{root,policy,install}=world();
 try{const a=partitionGroupV1(install("door","a"),[install("kernel","a")]),first=acquirePartitionGroupV1(root,"door",["kernel"],a,policy);releasePartitionPinV1(root,first.token,policy);
  const b=partitionGroupV1(install("door","b"),[install("kernel","b")]),second=acquirePartitionGroupV1(root,"door",["kernel"],b,policy),digest=partitionGroupDigestV1(b);
  expect(quarantineOwnedPartitionV1(root,second.token,"0".repeat(64),policy)).toBe(false);expect(quarantineOwnedPartitionV1(root,second.token,digest,policy)).toBe(true);expect(readPartitionPinV1(root,second.token,policy)).toEqual(b);
  const fallback=acquirePartitionGroupV1(root,"door",["kernel"],b,policy);expect(fallback.committed).toBe(false);expect(fallback.group).toEqual(a);
  const sameDoor=partitionGroupV1(b.door,[install("sibling","c")]);expect(()=>acquirePartitionGroupV1(root,"door",["sibling"],sameDoor,policy)).toThrow("no-usable-partition-group-named");
  const c=partitionGroupV1(install("other-door","c"),[install("other-kernel","c")]),other=acquirePartitionGroupV1(root,"other-door",["other-kernel"],c,policy);expect(other.committed).toBe(true);expect(other.group).toEqual(c);
  for(const pin of[second.token,fallback.token,other.token])releasePartitionPinV1(root,pin,policy);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("partition quarantine vectors agree with independent SQLite selection",()=>{using db=new Database(":memory:");for(const row of quarantineCases){const result=db.query("SELECT json_extract(value,'$.id') AS id FROM json_each(?1) WHERE json_extract(value,'$.quarantined') = 0 ORDER BY CAST(key AS INTEGER) LIMIT 1").get(JSON.stringify(row.groups)) as {id:string}|null;expect(result?.id??null,row.name).toBe(row.expected);}});

const refusalOf=(body:()=>unknown):string=>{try{body();}catch(error){return String((error as Error).message);}return "";};

test("a refusal without any stored group says that none was examined",()=>{
 const{root,policy}=world();
 try{const message=refusalOf(()=>acquirePartitionGroupV1(root,"door",["kernel"],undefined,policy));expect(message).toContain("sealed.no-usable-partition-group-named");expect(message).toContain('"examined":"0"');expect(message).toContain('"members":"-"');}
 finally{rmSync(root,{recursive:true,force:true});}
});

test("a candidate whose captures disagree is refused naming the incoherent member and the path on which they disagree",()=>{
 const{root,policy,install}=world();
 try{
  const door=install("door","a"),kernel=install("kernel","a"),receipt=sealedEntryOfV1(root,"kernel",policy).receipt(kernel.digest),text=JSON.parse(readFileSync(receipt,"utf8"));
  text.tree.files=[["shared","b".repeat(64),"stamp"]];writeFileSync(receipt,JSON.stringify(text));
  const message=refusalOf(()=>acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(door,[kernel]),policy));
  expect(message).toContain('"examined":"1"');expect(message).toContain("trees-incoherent kernel (shared)");
 }finally{rmSync(root,{recursive:true,force:true});}
});
