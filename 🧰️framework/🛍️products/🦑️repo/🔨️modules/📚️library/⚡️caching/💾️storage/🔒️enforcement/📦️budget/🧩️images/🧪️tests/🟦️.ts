/** 🧩️ Tests for the split of a partition into several images: the schema bound of 32 GiB per image, the re-layout plan and the physical move below a fake image lifecycle, all checked against an independent Python model. */
import{test,expect}from"bun:test";
import{linkSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync,existsSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{nativeImageShardFoldV1,nativeImageShardHomeLayoutV1,nativeImageShardLayoutsV1,readNativeImageShardLedgerV1,requireNativeImageShardRuleV1,type NativeImageShardLayoutV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import cases from"./🔣️.json"with{type:"json"};
import{relayoutRepositoryPartitionV1,repositoryPartitionImageOfV1,repositoryRelayoutPlanV1,type RepositoryPartitionImageV1}from"../🟦️.ts";
const GiB=1073741824,rule=requireNativeImageShardRuleV1(cases.rule);
const python=(source:string,input:unknown):unknown=>{const run=Bun.spawnSync(["python3","-I","-c",source,JSON.stringify(input)]);expect(run.exitCode,run.stderr.toString()).toBe(0);return JSON.parse(run.stdout.toString());};
test("the re-layout plan: the cases are answered by the implementation and by the independent model",()=>{
 const model=`import json,sys,re,hashlib
d=json.loads(sys.argv[1]);rule=d["rule"];A=".relayout-";out={}
def ident(k):return k if re.fullmatch(r"[a-z0-9]{1,12}",k) else "x"+hashlib.sha256(k.encode()).hexdigest()[:11]
for c in d["plans"]:
    steps=[]
    for i,r in enumerate(rule["roots"]):
        names=c["children"].get(r["prefix"],[]);asides={n[len(A):] for n in names if n.startswith(A)}
        keys=sorted({n for n in names if not n.startswith(A)}|asides)
        for k in keys:
            if not re.match(r["pattern"],k):continue
            steps.append({"id":ident(k),"key":k,"root":i,"path":(r["prefix"]+"/"+k) if r["prefix"] else k,"action":"attach" if ident(k) in c["live"] and k not in asides else "migrate"})
    out[c["id"]]=steps
print(json.dumps(out))`;
 const independent=python(model,{rule,plans:cases.plans}) as Record<string,unknown>;
 for(const row of cases.plans){
  const live=new Map(row.live.map(id=>[id,{id,key:id,root:0,path:"",capacityBytes:GiB}]));
  const plan=repositoryRelayoutPlanV1(rule,prefix=>(row.children as Record<string,string[]>)[prefix]??[],live);
  expect(plan,row.id).toEqual(row.steps as never);expect(independent[row.id],row.id).toEqual(row.steps);
 }
});
function fixture(){
 const directory=mkdtempSync(join(tmpdir(),"semio-relayout-")),home=nativeImageShardHomeLayoutV1(directory),mounted=new Set<string>([home.mountPoint]);
 const put=(path:string,text:string)=>{const file=join(home.mountPoint,path);mkdirSync(join(file,".."),{recursive:true});writeFileSync(file,text);};
 put("u/l/pdf7c0a/t/a.bin","lane-a");put("u/l/p4fa76d/t/b.bin","lane-b");put("u/sealed/s1","sealed");put("u/w/w1","work");put("u/ballast/keep","home");put("cargo/home/registry/c1","crate");put("components/runs/r1","run");put("b/p/keep","home");
 const lifecycle={
  async create(layout:NativeImageShardLayoutV1,capacityBytes:number){mkdirSync(layout.directory,{recursive:true});writeFileSync(layout.image,"");writeFileSync(layout.receipt,JSON.stringify({capacityBytes}));},
  async attach(layout:NativeImageShardLayoutV1){mkdirSync(layout.mountPoint,{recursive:true});mounted.add(layout.mountPoint);},
  async detach(layout:NativeImageShardLayoutV1){mounted.delete(layout.mountPoint);},
  async retire(layout:NativeImageShardLayoutV1){mounted.delete(layout.mountPoint);rmSync(layout.directory,{recursive:true,force:true});}
 };
 const run=(reserveBytes=0,check:()=>void=()=>{})=>relayoutRepositoryPartitionV1({directory,rule,platform:"darwin",lifecycle:lifecycle as never,lock:body=>body(),hostFreeBytes:()=>200*GiB,reserveBytes,now:()=>1,check,mounted:path=>mounted.has(path)});
 return{directory,home,put,run,mounted};
}
test("the re-layout gives every declared sub-area its own image at its logical path, keeps every file where it was and is repeatable",async()=>{
 const{directory,home,run}=fixture();
 try{
  const first=await run();
  expect(first.status).toBe("done");expect(first.steps.map(step=>step.result)).toEqual(Array(6).fill("born"));expect(first.movedBytes).toBe(["lane-a","lane-b","sealed","work","crate","run"].reduce((sum,text)=>sum+text.length,0));
  const read=(path:string)=>readFileSync(join(home.mountPoint,path),"utf8");
  expect([read("u/l/pdf7c0a/t/a.bin"),read("u/l/p4fa76d/t/b.bin"),read("u/sealed/s1"),read("u/w/w1"),read("cargo/home/registry/c1"),read("components/runs/r1"),read("u/ballast/keep"),read("b/p/keep")]).toEqual(["lane-a","lane-b","sealed","work","crate","run","home","home"]);
  expect(readdirSync(join(home.mountPoint,"u/l")).sort()).toEqual(["p4fa76d","pdf7c0a"]);expect(readdirSync(home.mountPoint).some(name=>name.startsWith(".relayout-"))).toBe(false);
  const live=nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory));expect([...live.keys()].sort()).toEqual(["cargo","components","p4fa76d","pdf7c0a","sealed","w"]);
  for(const record of live.values())expect(record.capacityBytes).toBeLessThanOrEqual(32*GiB);
  const layouts=nativeImageShardLayoutsV1(directory,live);expect(layouts.map(layout=>layout.id)).toEqual(["home","cargo","components","p4fa76d","pdf7c0a","sealed","w"]);
  const images=layouts.map(layout=>({...layout,logicalPath:layout.mountPoint.slice(home.mountPoint.length+1)})) as RepositoryPartitionImageV1[];
  expect(repositoryPartitionImageOfV1(images,"u/l/pdf7c0a/t/a.bin").id).toBe("pdf7c0a");expect(repositoryPartitionImageOfV1(images,"u/ballast/keep").id).toBe("home");expect(repositoryPartitionImageOfV1(images,"cargo/home/x").id).toBe("cargo");
  const again=await run();expect(again.steps.map(step=>step.result)).toEqual(Array(6).fill("attached"));expect(again.movedBytes).toBe(0);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test.skipIf(process.platform==="win32")("a crash-aside discards process-local FIFO and socket endpoints while ordinary cache content resumes",async()=>{
 const{directory,home,run}=fixture();
 try{
  for(const row of cases.special){
   const path=join(home.mountPoint,row.path);
   mkdirSync(join(path,".."),{recursive:true});
   const made=python(`import json,os,sys\np=json.loads(sys.argv[1]);os.mkfifo(p["path"],0o600);print(json.dumps({"kind":p["kind"],"present":True}))`,{...row,path});
   expect(made).toEqual({kind:"fifo",present:true});
  }
  const moved=await run();expect(moved.status).toBe("done");
  const paths=cases.special.map(row=>({id:row.id,source:join(home.mountPoint,row.path),aside:join(home.mountPoint,".relayout-cargo",row.path.slice("cargo/".length))}));
  const independent=python(`import json,os,sys\nprint(json.dumps([{"id":r["id"],"source":os.path.lexists(r["source"]),"aside":os.path.lexists(r["aside"])} for r in json.loads(sys.argv[1])]))`,paths) as readonly Readonly<{id:string;source:boolean;aside:boolean}>[];
  expect(independent).toEqual(cases.special.map(row=>({id:row.id,source:false,aside:false})));
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("a volume below its reserve stops the move cleanly and a repeat resumes it; an unmounted home image is left alone",async()=>{
 const{directory,home,run,mounted}=fixture();
 try{
  const stopped=await run(1000*GiB);expect(stopped.status).toBe("space");expect(stopped.movedBytes).toBe(0);
  expect(existsSync(join(home.mountPoint,"u/l/.relayout-p4fa76d/t/b.bin"))).toBe(true);
  const resumed=await run();expect(resumed.status).toBe("done");expect(readFileSync(join(home.mountPoint,"u/l/p4fa76d/t/b.bin"),"utf8")).toBe("lane-b");expect(existsSync(join(home.mountPoint,"u/l/.relayout-p4fa76d"))).toBe(false);
  mounted.delete(home.mountPoint);expect((await run()).status).toBe("unmounted");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("hard-linked aliases survive completed and interrupted relayout",async()=>{
 let observedPartialRemoval=false;
 for(const row of cases.hardlinks)for(let stop=1;stop<=100;stop++){
  const {directory,home,run}=fixture();try{const paths=row.paths.map(path=>join(home.mountPoint,path));mkdirSync(join(paths[1]!,".."),{recursive:true});linkSync(paths[0]!,paths[1]!);let checks=0;try{await run(0,()=>{if(++checks===stop)throw Error("cancel");});}catch(error){expect((error as Error).message).toBe("cancel");const aside=join(home.mountPoint,"u/l/.relayout-pdf7c0a"),remaining=[existsSync(join(aside,"t/a.bin")),existsSync(join(aside,"deep/alias.bin"))];if(remaining[0]!==remaining[1]){observedPartialRemoval=true;expect(paths.every(existsSync)).toBe(true);}}const result=await run();expect(result.status).toBe("done");const actual=python(`import json,os,sys\np=json.loads(sys.argv[1]);s=[os.stat(x) for x in p];print(json.dumps({"same":len({(x.st_dev,x.st_ino) for x in s})==1,"contents":[open(x).read() for x in p]}))`,paths);expect(actual,row.id).toEqual({same:true,contents:row.paths.map(()=>row.content)});}
  finally{rmSync(directory,{recursive:true,force:true});}
 }
 expect(observedPartialRemoval).toBe(true);
},30000);

test("short mount-root staging survives cancellation beside a deep leaf",async()=>{
 const{directory,home,run}=fixture();try{const root=join(home.mountPoint,"u/l/pdf7c0a"),parent=join(root,"t"),leaf="p".repeat(240-parent.length-1),target=join(parent,leaf);expect(target.length).toBeLessThanOrEqual(256);expect((target+".relayout-"+"0".repeat(24)).length).toBeGreaterThan(256);writeFileSync(target,"deep content");let seen=false;try{await run(0,()=>{if(existsSync(root)){const stages=readdirSync(root).filter(name=>name.startsWith(".r-"));if(stages.length){expect(join(root,stages[0]!).length).toBeLessThanOrEqual(256);seen=true;throw Error("cancel-stage");}}});}catch(error){expect((error as Error).message).toBe("cancel-stage");}expect(seen).toBe(true);expect(readdirSync(root).filter(name=>name.startsWith(".r-"))).toEqual([]);expect((await run()).status).toBe("done");expect(readFileSync(target,"utf8")).toBe("deep content");}finally{rmSync(directory,{recursive:true,force:true});}
});
