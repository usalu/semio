/** 🕰️ Contract: the save of a module graph that waits for its delay holds the graph and nothing else, so the walk nodes and source rows of an owner that finished while a save was pending are freed with the owner (a save that held the cache of the owner that scheduled it kept about 80 MB for every owner finished inside the 30 s delay, and every save queued behind a slow one kept its own), and the stored graph still names what every owner reached (a Python reachability of the owner files).
 * @see ../../🟨️.mjs */
import{expect,setDefaultTimeout,test}from"bun:test";
import{mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{spawnSync}from"node:child_process";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{loadClosureGraphV1}from"../../🟨️.mjs";
import spec from"./🔣️.json";

setDefaultTimeout(180000);
type Expected=Record<string,{retainedCaches:number;reached:string[][]}>;
const independent=()=>{
 const ran=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(ran.status,ran.stderr).toBe(0);return JSON.parse(ran.stdout) as Expected;
};
const turn=()=>new Promise(resolve=>setTimeout(resolve,50));
const settle=async()=>{for(let round=0;round<5;round++){await turn();for(let at=0;at<4;at++)Bun.gc(true);}await turn();};

test("a pending graph save holds no owner cache and the stored graph names what every owner reached",async()=>{
 const oracle=independent(),inference=await import("../../../../🟨️.mjs");await inference.libraryBootstrap;
 const scripts=await import("../../../🟨️.mjs");
 const environment=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 for(const{name,owners}of spec.cases){
  const root=realpathSync(mkdtempSync(join(tmpdir(),"pending-save-"))),stores=realpathSync(mkdtempSync(join(tmpdir(),"pending-save-store-")));
  process.env.SEMIO_MACHINE_STATE_DIRECTORY=stores;
  try{
   writeFileSync(join(root,"shared.ts"),spec.shared);
   const finished:WeakRef<object>[]=[];
   const run=async(at:number)=>{
    writeFileSync(join(root,`owner-${at}.ts`),`import "./shared.ts"; export const owner${at}=${at};\n`);
    const cache=Object.assign(scripts.createScriptInputCache({workspaceRoot:root}),{generatedOutput:()=>undefined});
    await scripts.closureGraphAnswerV1(cache,root,{roots:[join(root,`owner-${at}.ts`)],requiredSources:true},{});
    finished.push(new WeakRef(cache));
   };
   for(let at=0;at<owners;at++)await run(at);
   await settle();
   expect(finished.filter(held=>held.deref()!==undefined).length,name).toBe(oracle[name]!.retainedCaches);
   await scripts.flushClosureGraphsV1(undefined);
   const stored=(await loadClosureGraphV1(scripts.closureGraphDirectoryV1(root)))!;
   for(let at=0;at<owners;at++)expect(stored.reach([JSON.stringify([`{workspaceRoot}/owner-${at}.ts`,1,1,"",null])]).names,name).toEqual(oracle[name]!.reached[at]);
  }finally{
   await scripts.flushClosureGraphsV1(undefined);
   if(environment===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=environment;
   rmSync(root,{recursive:true,force:true});rmSync(stores,{recursive:true,force:true});
  }
 }
});
