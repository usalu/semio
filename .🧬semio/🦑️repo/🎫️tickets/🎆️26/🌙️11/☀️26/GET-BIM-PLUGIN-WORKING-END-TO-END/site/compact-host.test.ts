import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { writeCandidate } from "./compact-candidate.mjs";
import { serveCompactCandidateV1 } from "./compact-host.mjs";
import { sitePromotionReceiptTextV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

test("pinned compact host serves only declared logical paths with MIME and ranges", async () => {
  const generated = resolve(import.meta.dir, "../🗑️generated"); await mkdir(generated, {recursive:true});
  const temp = await mkdtemp(join(generated,"host-")); const candidate = temp + "-c";
  try {
    const files = [{path:"index.html",source:Buffer.from("home")},{path:"assets/🐙.wasm",source:Buffer.from("abcdef")},{path:"release.json",source:Buffer.from('{"route":"/active/"}')}];
    const rows = files.map(({path,source})=>({path,bytes:source.length,sha256:createHash("sha256").update(source).digest("hex")})).sort((a,b)=>a.path<b.path?-1:1);
    const seal = Buffer.from(sitePromotionReceiptTextV1(rows)); const pin=createHash("sha256").update(seal).digest("hex");
    await writeCandidate(candidate,files,{seal});
    await expect(serveCompactCandidateV1(candidate,"0".repeat(64))).rejects.toThrow();
    const host=await serveCompactCandidateV1(candidate,pin);
    try {
      expect(await (await fetch(host.origin)).text()).toBe("home");
      const { request } = await import("node:http"); const { gunzipSync } = await import("node:zlib");
      const raw = (headers: Record<string,string>) => new Promise<any>((done,reject) => { const req=request(host.origin+"/assets/🐙.wasm",{headers},res=>{const chunks: Buffer[]=[]; res.on("data",chunk=>chunks.push(chunk));res.on("end",()=>done({status:res.statusCode,headers:res.headers,body:Buffer.concat(chunks)}));});req.on("error",reject);req.end();});
      const zipped=await raw({"accept-encoding":"gzip"});expect(zipped.headers["content-encoding"]).toBe("gzip");expect(gunzipSync(zipped.body).toString()).toBe("abcdef");
      expect((await raw({"accept-encoding":"gzip;q=0, *;q=1"})).headers["content-encoding"]).toBeUndefined();
      const rawRange=await raw({"accept-encoding":"gzip",range:"bytes=1-3"});expect(rawRange.headers["content-encoding"]).toBeUndefined();expect(rawRange.body.toString()).toBe("bcd");
      const asset=await fetch(host.origin+"/assets/🐙.wasm",{headers:{range:"bytes=1-3"}});
      expect(asset.status).toBe(206); expect(asset.headers.get("content-type")).toBe("application/wasm"); expect(asset.headers.get("content-range")).toBe("bytes 1-3/6"); expect(await asset.text()).toBe("bcd");
      expect((await fetch(host.origin+"/assets/🐙.wasm",{headers:{range:"bytes=9-"}})).status).toBe(416);
      expect((await fetch(host.origin+"/objects/unknown")).status).toBe(404);
      expect((await fetch(host.origin+"/%2e%2e%2findex.html")).status).toBe(404);
      expect(await (await fetch(host.origin+"/release.json")).json()).toEqual({route:"/active/"});
      const manifest=JSON.parse(await (await import("node:fs/promises")).readFile(join(candidate,"manifest.json"),"utf8"));
      await writeFile(join(candidate,"objects",manifest.entries.find((r:any)=>r.path==="index.html").sha256),"evil");
      expect((await fetch(host.origin)).status).toBe(404);
      await host.close(); await expect(fetch(host.origin)).rejects.toThrow();
    } finally { await host.close(); }
  } finally { await rm(temp,{recursive:true,force:true}); await rm(candidate,{recursive:true,force:true}); }
});


test("union serves compact active release with only reviewed old assets", async () => {
 const { spawn } = await import("node:child_process"); const { symlink, unlink } = await import("node:fs/promises");
 const generated=resolve(import.meta.dir,"../🗑️generated"); await mkdir(generated,{recursive:true}); const work=await mkdtemp(join(generated,"u-")), candidate=work+"-c", old=join(work,"old"), current=join(work,"current"), baselinePath=join(work,"baseline.json"); let child:any;
 const hash=(data:any)=>createHash("sha256").update(data).digest("hex");
 try {
  await mkdir(join(old,"old.hash"),{recursive:true}); await writeFile(join(old,"old.hash","asset"),"abcdefghij"); await writeFile(join(old,"release.json"),JSON.stringify({trees:["/old.hash/"]})); await writeFile(join(old,"index.html"),"old"); await symlink(old,current);
  const baseline=JSON.stringify({schema:"bim-pages-checkout/v1",committedTrees:["old.hash"],currentTrees:[],files:[{path:"old.hash/asset",bytes:10,sha256:hash("abcdefghij"),executable:false}]}); await writeFile(baselinePath,baseline);
  const input=[{path:"index.html",source:Buffer.from("new")},{path:"new.hash/app.js",source:Buffer.from("active")}]; const rows=input.map(({path,source})=>({path,bytes:source.length,sha256:hash(source)})).sort((a,b)=>a.path<b.path?-1:1); const seal=Buffer.from(sitePromotionReceiptTextV1(rows)),pin=hash(seal); await writeCandidate(candidate,input,{seal});
  const net=await import("node:net"); const probe=net.createServer(); await new Promise<void>(done=>probe.listen(0,"127.0.0.1",done)); const port=(probe.address() as any).port; await new Promise<void>(done=>probe.close(()=>done()));
  child=spawn(process.execPath,[join(import.meta.dir,"pages-server.mjs"),current,String(port),join(work,"log"),"0","0","600",old,candidate,baselinePath,hash(baseline),"committed",pin]);
  await new Promise<void>((done,reject)=>{let output="";child.stdout.on("data",(chunk:any)=>{output+=chunk;if(output.includes("pages "))done();});child.once("exit",()=>reject(Error("union failed to start")));setTimeout(()=>reject(Error("union timeout")),10000).unref();});
  const origin=`http://127.0.0.1:${port}`; expect(await (await fetch(origin)).text()).toBe("old"); await unlink(current); await symlink(candidate,current);
  expect(await (await fetch(origin)).text()).toBe("new"); expect(await (await fetch(origin+"/new.hash/app.js")).text()).toBe("active");
  const range=await fetch(origin+"/old.hash/asset",{headers:{range:"bytes=2-4"}}); expect(range.status).toBe(206);expect(await range.text()).toBe("cde");
  expect((await fetch(origin+"/old.hash/unknown")).status).toBe(404); expect((await fetch(origin+"/objects/unknown")).status).toBe(404);
 } finally { if(child && child.exitCode===null){child.kill(); await new Promise(done=>child.once("exit",done));} await rm(work,{recursive:true,force:true}); await rm(candidate,{recursive:true,force:true}); }
});
