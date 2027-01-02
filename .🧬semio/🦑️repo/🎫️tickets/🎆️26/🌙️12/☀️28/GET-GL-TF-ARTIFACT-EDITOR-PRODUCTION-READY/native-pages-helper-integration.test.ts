import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, writeFile, readFile, rm } from "node:fs/promises";
import { join, dirname } from "node:path";
import { gunzipSync } from "node:zlib";
import { verifyNativeViteCoresV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧬️core-binding/🟦️.ts";
import { prepareReleaseV1, releaseSiteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🏷️release/🟦️.ts";
import { verifyDrawViteSourcesV2, verifyDrawViteStartupV2 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-pack/🧾️vite-source/🟦️.ts";
import { readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
const hash = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
test("Pages helpers bind native bytes, witness, release and promotion receipt", async () => {
 const root=await mkdtemp(join(import.meta.dir,"🗑️generated/native-pages-")), source=join(root,"source"), out=join(root,"candidate");
 const entry="✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🚀️entry/🟦️.ts", core="🔌️plugin-modules/sample/component.core.wasm", binding="🔌️plugin-modules/sample/component.js", script="assets/main.js";
 const input=Buffer.from("export const sample = 1;"), code=Buffer.from("console.log(1);"), bytes=Buffer.from([0,97,115,109,1,0,0,0]);
 const put=async(path:string,data:string|Uint8Array)=>{await mkdir(dirname(path),{recursive:true});await writeFile(path,data)};
 try {
  await put(join(root,entry),input); await put(join(source,script),code); await put(join(source,core),bytes); await put(join(source,binding),"getCoreModule(\"component.core.wasm\")"); await put(join(source,"index.html"),"<html><head><title>x</title></head><body><script type=\"module\" src=\"/assets/main.js\"></script></body></html>");
  const row=(path:string,data:Uint8Array)=>({path,bytes:data.length,sha256:hash(data)});
  await put(join(source,".semio-vite-sources.json"),JSON.stringify({version:2,owner:"os-dev:stdio-gltf:react",inputs:[row(entry,input)],outputs:[row(script,code)],startup:[script]}));
  const artifact={root:source,files:[core],fileBytes:{[core]:bytes.length},fileDigests:{[core]:hash(bytes)}}, observations=[{pluginId:"sample",directory:"sample",file:"component.core.wasm",bytes:bytes.length,sha256:hash(bytes)}];
  const cores=await verifyNativeViteCoresV1(artifact,observations), before=await verifyDrawViteSourcesV2(root,source,undefined,"stdio-gltf");
  const site={...releaseSiteV1("stdio-gltf"),social:undefined,icons:undefined};
  const prepared=await prepareReleaseV1({source,output:out,workspace:root,site,kind:"release",coreContent:cores,start:before.startup.map(x=>x.path)});
  verifyDrawViteStartupV2(prepared.release,before,await verifyDrawViteSourcesV2(root,source,undefined,"stdio-gltf"));
  await verifyNativeViteCoresV1(artifact,observations); await prepared.publishReceipt();
  const manifest=await readFile(join(out,SITE_MANIFEST)); const receipt=await readSitePromotionCandidateV1(out,hash(manifest));
  const encoded=prepared.release.files.find(x=>x.path.endsWith(".wasm.gz.bin"))!; expect(gunzipSync(await readFile(join(out,encoded.path)))).toEqual(bytes);
  expect(prepared.release.kind).toBe("release"); expect(receipt.files.some(x=>x.path==="semio-offline.js")).toBe(true); expect(receipt.files.some(x=>x.path==="semio-release.json")).toBe(true);
  const rejected = join(root, "rejected");
  const pending = await prepareReleaseV1({source,output:rejected,workspace:root,site,kind:"release",coreContent:cores,start:before.startup.map(x=>x.path)});
  await writeFile(join(root,entry),"changed"); await expect(verifyDrawViteSourcesV2(root,source,undefined,"stdio-gltf")).rejects.toThrow();
  expect(await readFile(join(rejected,SITE_MANIFEST)).then(()=>true,()=>false)).toBe(false); void pending;

  await writeFile(join(source,core),Buffer.from("modified")); await expect(verifyNativeViteCoresV1(artifact,observations)).rejects.toThrow();
 } finally { await rm(root,{recursive:true,force:true}); }
});
