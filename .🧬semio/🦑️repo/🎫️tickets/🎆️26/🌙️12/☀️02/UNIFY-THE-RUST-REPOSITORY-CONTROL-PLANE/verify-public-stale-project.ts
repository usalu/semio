/** 🧪️ Interrupts a stale project read while its real Graph image grant is pending. */
import {expect} from "bun:test";
import {createHash} from "node:crypto";
import {readFile,readdir} from "node:fs/promises";
import {join} from "node:path";

type Fixture={
 root:string;gate:string;request:readonly string[];environment:NodeJS.ProcessEnv;
 workspace:{invoke(body:(original:unknown)=>Promise<void>,options:{owner:string;maximumElapsedMilliseconds:number;arguments:readonly string[]}):Promise<unknown>};
 marker:string;load(path:string):Promise<any>;library:string;pointer:string;pointerBytes:Uint8Array;
};

export async function interruptStaleProjectV1({root,gate,request,environment,workspace,marker,load,library,pointer,pointerBytes}:Fixture){
 const [{acquireResourceLease},{createIssuedResourceControlV1},{machinePathV1},{repositoryCacheBudgetV1}]=await Promise.all([
  load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),
  load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"),
  load("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),
  load(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),
 ]);
 await workspace.invoke(async original=>{
  const control=createIssuedResourceControlV1(original,"test:stale-project-cancel",0);
  const directory=machinePathV1(root,".cache/b/l/m/data");
  const resource="native-fixed-image:"+repositoryCacheBudgetV1(root).partitions.graph.directory;
  const queue=join(directory,createHash("sha256").update(resource).digest("hex")+".queue");
  const writer=await acquireResourceLease({directory,resource,mode:"exclusive",signal:control.signal,control});
  try{
   const child=Bun.spawn([gate,"--repo",root,...request],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
   const stdout=new Response(child.stdout).text(),stderr=new Response(child.stderr).text();
   const queued=async()=>{
    for(const entry of await readdir(queue).catch(()=>[])){
     const row=await readFile(join(queue,entry),"utf8").then(JSON.parse).catch(()=>undefined);
     if(row?.pid===child.pid&&row.mode==="shared")return true;
    }
    return false;
   };
   try{
    const until=performance.now()+7000;
    while(!await queued()&&child.exitCode===null&&performance.now()<until)await Bun.sleep(20);
    expect(await queued()).toBe(true);
    const started=performance.now();
    child.kill("SIGINT");
    expect(await Promise.race([child.exited,Bun.sleep(3000).then(()=>null)])).toBe(130);
    const elapsedMs=performance.now()-started;
    expect(await stdout).toBe("");
    expect(await queued()).toBe(false);
    const notes=await stderr;
    expect(notes).not.toContain(marker);
    expect(notes).not.toContain("door.runtime");
    const id=/(?:Run|Lauf) (\S+): (?:output|Ausgabe)/u.exec(notes)?.[1];
    if(!id)throw Error("Missing cancelled Original run receipt");
    expect(JSON.parse(await readFile(join(root,".cache/f/runs",id,"run.json"),"utf8"))).toMatchObject({state:"finished",exitCode:130});
    console.log(JSON.stringify({cli:"show_project",stale:true,queued:true,exit:130,elapsedMs}));
   }finally{if(child.exitCode===null)child.kill("SIGTERM");await child.exited;}
  }finally{writer.release();}
  expect((await readFile(pointer)).equals(pointerBytes)).toBe(true);
 },{owner:"catalogue-fixture-stale-project-cancel",maximumElapsedMilliseconds:30000,arguments:request});
}
