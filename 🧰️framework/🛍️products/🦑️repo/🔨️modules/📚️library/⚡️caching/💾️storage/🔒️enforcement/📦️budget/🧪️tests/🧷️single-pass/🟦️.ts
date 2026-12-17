/** 🧷️ The Rust envelope of the resolved repository budget is derived from the one resolved rust capacity of that pass: sizing the image a second time against a host that changed in between made `repo run` fail with "Rust cache envelope disagrees with repository total budget". The independent Python model sizes both moments.
 * @see ../../🟦️.ts */
import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import policy from"../../🔣️policy.json"with{type:"json"};
import storage from"../../../../../🔣️policy.json"with{type:"json"};
import fixture from"./🔣️.json"with{type:"json"};
import{pinHostFreeBytesForSizingV1,repositoryCacheBudgetV1}from"../../🟦️.ts";
import{repositoryStrictStorageAtV1,repositoryStrictStorageV1}from"../../../🟦️.ts";
const model=`import json,sys
r,a,hosts=json.loads(sys.argv[1]),json.loads(sys.argv[2]),json.loads(sys.argv[3])
out=[]
for free in hosts:
    share=free*(100-r["hostFreeReservePercent"])//100
    minimum=max(r["floorBytes"],min(r["minimumBytes"],share//r["alignBytes"]*r["alignBytes"]))
    wanted=-(-r["needBytes"]*(100+r["headroomPercent"])//100)
    target=min(wanted,max(min(r["maximumBytes"],a["cap"],share),minimum))
    cap=max(minimum,target//r["alignBytes"]*r["alignBytes"])
    out.append({"capacityBytes":cap,"filesystemBytes":a["filesystemBytes"]+cap-a["capacityBytes"]})
print(json.dumps(out))`,CAP=34359738368,authored=storage.storage.strictStorage;
const at=<T>(bytes:number,body:()=>T):T=>{pinHostFreeBytesForSizingV1(bytes);try{return body();}finally{pinHostFreeBytesForSizingV1(undefined);}};
test("the rust envelope follows the budget resolved in the same pass and the independent model agrees on both moments",()=>{
 const hosts=fixture.hosts.flatMap(row=>[row.firstFreeBytes,row.laterFreeBytes]),run=Bun.spawnSync(["python3","-I","-c",model,JSON.stringify(policy.elastic.rust),JSON.stringify({...authored,cap:CAP}),JSON.stringify(hosts)]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);const expected=JSON.parse(run.stdout.toString()) as {capacityBytes:number;filesystemBytes:number}[];
 fixture.hosts.forEach((row,index)=>{
  const root=mkdtempSync(join(tmpdir(),"budget-single-pass-"));
  try{
   mkdirSync(join(root,".cache","b"),{recursive:true});
   const budget=at(row.firstFreeBytes,()=>repositoryCacheBudgetV1(root)).partitions.rust,envelope=at(row.firstFreeBytes,()=>repositoryStrictStorageAtV1(root,()=>budget.capacityBytes));
   expect(budget.capacityBytes,row.name).toBe(expected[index*2]!.capacityBytes);expect(budget.filesystemBytes,row.name).toBe(expected[index*2]!.filesystemBytes);
   expect(envelope.capacityBytes,row.name).toBe(budget.capacityBytes);expect(envelope.filesystemBytes,row.name).toBe(budget.filesystemBytes);expect(envelope.directory,row.name).toBe(budget.directory);
   const later=at(row.laterFreeBytes,()=>repositoryStrictStorageV1(root));
   expect(later.capacityBytes,row.name).toBe(expected[index*2+1]!.capacityBytes);expect(later.filesystemBytes,row.name).toBe(expected[index*2+1]!.filesystemBytes);
   expect(at(row.laterFreeBytes,()=>repositoryCacheBudgetV1(root)).partitions.rust.capacityBytes,row.name).toBe(later.capacityBytes);
  }finally{rmSync(root,{recursive:true,force:true});}
 });
});
