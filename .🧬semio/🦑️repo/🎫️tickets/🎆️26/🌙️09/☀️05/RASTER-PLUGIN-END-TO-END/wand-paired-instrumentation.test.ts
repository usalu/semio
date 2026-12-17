import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import { instrumentWandGuest, instrumentWandTransport } from "./wand-paired-instrumentation.ts";

test("guest probe rejects drift and preserves both original calls", async()=>{
 const path=new URL("./🗑️generated/raster-guest-pixel-close-web/semio_hub_raster_component.js",import.meta.url);
 const input=await readFile(path,"utf8"), output=instrumentWandGuest(input);
 expect(output).toContain("try{return await poll$1(...args)} finally");
 expect(output).toContain("const params = [...arguments].slice(1)");
 expect(output).toContain("stage:null");
 expect(()=>instrumentWandGuest(output)).toThrow();
 expect(()=>instrumentWandGuest(input.replace("poll: poll$1,",""))).toThrow();
 new Bun.Transpiler({loader:"js"}).transformSync(output);
});

test("transport probe captures exact request and leaves the timing publisher intact",()=>{
 const input='if (message.kind === "result" && message.ok && message.timings) publishShardWorkerTurnSpans(message.timings, answeredAtEpochMs, entry.actorId);', output=instrumentWandTransport(input);
 expect(output).toContain("publishShardWorkerTurnSpans(message.timings, answeredAtEpochMs, entry.actorId)"); expect(output).toContain("requestId:message.requestId");
 expect(()=>instrumentWandTransport("missing")).toThrow();
 new Bun.Transpiler({loader:"js"}).transformSync(output);
});

test("candidate witness rejects changed indexed owner and retains byte identities", async()=>{
 const {witnessWandCandidate}=await import("./wand-paired-witness.ts");const fs=await import("node:fs/promises"),path=await import("node:path"),crypto=await import("node:crypto");
 const generated=path.join(import.meta.dir,"🗑️generated");await fs.mkdir(generated,{recursive:true});const dir=await fs.mkdtemp(path.join(generated,"wand-witness-"));
 try {
  const selection="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️select-pixels";
  const owners=[selection+"/🦀️.rs",selection+"/📦️coverage/🦀️.rs","🧰️framework/🔨️modules/🔲️pixels/✍️editing/🦀️.rs"].map(p=>path.resolve(p));
  const sha=(v:Uint8Array)=>crypto.createHash("sha256").update(v).digest("hex"),artifact=path.join(dir,"semio_hub_raster_component.wasm"),rpath=path.join(dir,"receipt.json"),cap=path.join(dir,"capture.json");
  const data=Buffer.from("candidate");await fs.writeFile(artifact,data);await fs.writeFile(path.join(dir,"semio_hub_raster_component.js"),"js");await fs.writeFile(path.join(dir,"semio_hub_raster_component.core.wasm"),"core");
  const write=async(bad:boolean)=>{const hashes=await Promise.all(owners.map(async p=>sha(await fs.readFile(p))));if(bad)hashes[0]="0".repeat(64);const receipt=Buffer.from(JSON.stringify({strings:[...owners,artifact],inputs:owners.map((_,i)=>[i,"file",hashes[i]]),units:[{message:{filenames:[artifact]},artifacts:[{path:3,sha256:sha(data)}]}]}));await fs.writeFile(rpath,receipt);await fs.writeFile(cap,JSON.stringify({exit:{status:0},receipt:{path:rpath,sha256:sha(receipt)}}));};
  await write(false);const result=await witnessWandCandidate(cap,dir);expect(result.sources.length).toBe(3);expect(result.browserFiles.length).toBe(2);expect(result.transpilationLink).toBe("not-independently-verified");
  await write(true);await expect(witnessWandCandidate(cap,dir)).rejects.toThrow("source owner differs");
 } finally {await fs.rm(dir,{recursive:true,force:true});}
});
