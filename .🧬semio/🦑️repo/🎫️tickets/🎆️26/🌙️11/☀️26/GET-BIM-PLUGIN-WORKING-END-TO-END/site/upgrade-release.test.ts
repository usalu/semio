import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import vectors from "./upgrade-resource-vectors.json";
import { createHash } from "node:crypto";
import { mkdir,mkdtemp,rm,writeFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import { writeCandidate } from "./compact-candidate.mjs";
import { serveCompactCandidateV1 } from "./compact-host.mjs";
import { readUpgradeReleaseV1, candidateResourceLoadedV1 } from "./upgrade-release.mjs";
import { candidateRelease } from "./upgrade-proof-run.mjs";
import { sitePromotionReceiptTextV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
test("reads a real sealed compact logical release through the pinned host",async()=>{
 const generated=resolve(import.meta.dir,"../🗑️generated");await mkdir(generated,{recursive:true});const tmp=await mkdtemp(join(generated,"upgrade-r-")),candidate=tmp+"-c";
 const release={trees:["/🔌️plugin-modules.1234567890abcdef/"],large:{}},files=[{path:"index.html",source:Buffer.from("home")},{path:"release.json",source:Buffer.from(JSON.stringify(release))}],rows=files.map(({path,source})=>({path,bytes:source.length,sha256:digest(source)})).sort((a,b)=>a.path<b.path?-1:1),seal=Buffer.from(sitePromotionReceiptTextV1(rows)),pin=digest(seal);
 let host;try{await writeCandidate(candidate,files,{seal});host=await serveCompactCandidateV1(candidate,pin);expect(await readUpgradeReleaseV1({candidate,origin:host.origin,pin})).toEqual(release);expect(await candidateRelease(candidate,pin)).toBe(digest(Buffer.from(JSON.stringify(release))));await expect(readUpgradeReleaseV1({candidate,origin:host.origin,pin:"x"})).rejects.toThrow();}
 finally{await host?.close();await rm(tmp,{recursive:true,force:true});await rm(candidate,{recursive:true,force:true});}
});
test("physical release remains readable and malformed compact replies fail closed",async()=>{
 const generated=resolve(import.meta.dir,"../🗑️generated");await mkdir(generated,{recursive:true});const tmp=await mkdtemp(join(generated,"upgrade-p-"));
 try{await writeFile(join(tmp,"release.json"),JSON.stringify({trees:["/old-tree/"]}));expect((await readUpgradeReleaseV1({candidate:tmp})).trees).toEqual(["/old-tree/"]);
 for(const body of ["bad",JSON.stringify({trees:["/invalid/"],large:{}})])await expect(readUpgradeReleaseV1({candidate:tmp,origin:"http://localhost",pin:"a".repeat(64),request:async()=>new Response(body,{status:200,headers:{etag:'"'+digest(Buffer.from(body))+'"'}})})).rejects.toThrow();
 }finally{await rm(tmp,{recursive:true,force:true});}
});


test("both legacy cohorts read the compact release through the switched verified union",async()=>{
 const { spawn }=await import("node:child_process"),{ createServer }=await import("node:net"),{ symlink,unlink }=await import("node:fs/promises");
 const generated=resolve(import.meta.dir,"../🗑️generated");await mkdir(generated,{recursive:true});const work=await mkdtemp(join(generated,"upgrade-u-")),candidate=work+"-c",old=join(work,"old"),link=join(work,"current"),baselinePath=join(work,"baseline.json");let child:any;
 const release={trees:["/🔌️plugin-modules.1234567890abcdef/"],large:{}},files=[{path:"index.html",source:Buffer.from("new")},{path:"release.json",source:Buffer.from(JSON.stringify(release))}],rows=files.map(({path,source})=>({path,bytes:source.length,sha256:digest(source)})).sort((a,b)=>a.path<b.path?-1:1),seal=Buffer.from(sitePromotionReceiptTextV1(rows)),pin=digest(seal);
 try{
  await mkdir(join(old,"legacy"),{recursive:true});await writeFile(join(old,"legacy","asset"),"legacy-asset");await writeFile(join(old,"index.html"),"old");await writeFile(join(old,"storage-worker.js"),"worker");
  const previous=JSON.stringify({trees:["/legacy/"],large:{}});await writeFile(join(old,"release.json"),previous);
  const oldRows=[{path:"legacy/asset",value:"legacy-asset"},{path:"index.html",value:"old"},{path:"storage-worker.js",value:"worker"},{path:"release.json",value:previous}].map(({path,value})=>({path,bytes:Buffer.byteLength(value),sha256:digest(Buffer.from(value)),executable:false}));
  const baseline=JSON.stringify({schema:"bim-pages-checkout/v1",head:"1".repeat(40),committedTrees:["legacy"],currentTrees:["legacy"],files:oldRows});await writeFile(baselinePath,baseline);await writeCandidate(candidate,files,{seal});
  for(const cohort of ["committed","current"]){
   await symlink(old,link);const socket=createServer();await new Promise<void>(done=>socket.listen(0,"127.0.0.1",done));const port=(socket.address() as any).port;await new Promise<void>(done=>socket.close(()=>done()));
   const testPreload=process.env.BIM_FROZEN_TEST_RECEIPT?["--preload",join(import.meta.dir,"../bim-frozen-compact-preload.ts")]:[];
   child=spawn(process.execPath,[...testPreload,join(import.meta.dir,"pages-server.mjs"),link,String(port),join(work,`log-${cohort}`),"0","0","600",old,candidate,baselinePath,digest(Buffer.from(baseline)),cohort,pin],{stdio:["ignore","pipe","pipe"],env:{...process.env,...(cohort === "current" ? {SEMIO_UPGRADE_STRICT:"1"} : {})}});
   await new Promise<void>((done,reject)=>{let text="",error="";const timer=setTimeout(()=>reject(Error("union startup timed out "+error)),10000);child.stderr.on("data",(chunk:Buffer)=>{error=(error+chunk).slice(-2000);});child.stdout.on("data",(chunk:Buffer)=>{text=(text+chunk).slice(-2000);if(text.includes("pages ")){clearTimeout(timer);done();}});child.once("close",()=>{clearTimeout(timer);reject(Error("union exited "+error));});});
   if(cohort === "current"){const originOld=`http://127.0.0.1:${port}`;expect((await fetch(originOld+"/release.json")).status).toBe(200);await writeFile(join(old,"release.json"),"tampered");expect((await fetch(originOld+"/release.json")).status).toBe(404);await writeFile(join(old,"release.json"),previous);}
   await unlink(link);await symlink(candidate,link);const origin=`http://127.0.0.1:${port}`;
   expect(await readUpgradeReleaseV1({candidate,origin,pin})).toEqual(release);const oldAsset=await fetch(origin+"/legacy/asset",{headers:{range:"bytes=0-5"}});expect(oldAsset.status).toBe(206);expect(await oldAsset.text()).toBe("legacy");
   child.kill();await new Promise(done=>child.once("exit",done));child=undefined;await unlink(link);
  }
 }finally{if(child&&child.exitCode===null){child.kill();await new Promise(done=>child.once("exit",done));}await rm(work,{recursive:true,force:true});await rm(candidate,{recursive:true,force:true});}
},15000);


test("refuses unavailable, stale or undigested compact release replies",async()=>{
 const body=JSON.stringify({trees:["/🔌️plugin-modules.1234567890abcdef/"],large:{}}),pin="a".repeat(64);let seen:any;
 const args={candidate:"/unused",origin:"http://localhost",pin};
 for(const response of [()=>new Response("no",{status:404}),()=>new Response(body,{status:200,headers:{etag:'"'+"0".repeat(64)+'"'}}),()=>new Response(body,{status:200,headers:{etag:'W/"'+digest(Buffer.from(body))+'"'}})])
   await expect(readUpgradeReleaseV1({...args,request:async (url:any,options:any)=>{seen={url:String(url),options};return response();}})).rejects.toThrow();
 expect(seen.url).toBe("http://localhost/release.json");expect(seen.options.cache).toBe("no-store");expect(seen.options.redirect).toBe("error");expect(seen.options.headers["accept-encoding"]).toBe("identity");
});


test("upgrade identity requires a same-origin candidate-only path",()=>{
 const origin="http://127.0.0.1:6363",candidate=["/new.hash/","/shared.hash/"],old=["shared.hash","old.hash/"];
 expect(candidateResourceLoadedV1(origin,candidate,old,[origin+"/new.hash/app.js"])).toBe(true);
 for(const url of [origin+"/shared.hash/app.js",origin+"/old.hash/app.js?next=/new.hash/", "https://elsewhere.invalid/new.hash/app.js", origin+"/new.hashish/app.js",origin+"/new.hash/"])expect(candidateResourceLoadedV1(origin,candidate,old,[url])).toBe(false);
 expect(candidateResourceLoadedV1(origin,["/shared.hash/"],["shared.hash"],[origin+"/shared.hash/a.js"])).toBe(false);
});


test("neutral pathname vectors agree with independent SQLite comparison",()=>{
 using db=new Database(":memory:");const q=db.query("select substr(?1,1,length('/new.hash/'))='/new.hash/' and length(?1)>length('/new.hash/') as result");
 for(const row of vectors.cases){expect(Boolean((q.get(row.pathname) as {result:number}).result)).toBe(row.result);expect(candidateResourceLoadedV1("http://localhost",["/new.hash/","/shared.hash/"],["shared.hash"],["http://localhost"+row.pathname])).toBe(row.result);}
});
