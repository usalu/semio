/** 📦 Bundle page and worker together while binding chunk custody in HTML. */
import assert from "node:assert/strict";
const once=(source:string,old:string,next:string)=>{assert.equal(source.split(old).length,2,old);return source.replace(old,()=>next)};
export function splitBuildSource(input:string):string {
 const old=`const worker = await bundle("edition-worker.ts", "edition-worker.js");
const script = await bundle("app.ts", "app.js", { IFC_WORKER_VERSION: JSON.stringify(version(worker)) });`;
 const next=`const compiled=await Bun.build({entrypoints:[join(root,"app.ts"),join(root,"edition-worker.ts")],target:"browser",minify:true,splitting:true,naming:{entry:"[name].[ext]",chunk:"ifc-chunk-[hash].[ext]",asset:"[name].[ext]"}});
assert.ok(compiled.success,compiled.logs.join("\\n"));
const entries=new Map<string,Uint8Array>();
for(const file of compiled.outputs){
  const name=file.path.replaceAll(String.fromCharCode(92),"/").split("/").pop()!;
  assert.ok(name==="app.js"||name==="edition-worker.js"||/^ifc-chunk-[a-z0-9]+[.]js$/u.test(name));
  assert.ok(!entries.has(name));
  entries.set(name,new Uint8Array(await file.arrayBuffer()));
}
const worker=entries.get("edition-worker.js"),script=entries.get("app.js");
assert.ok(worker&&script);
const chunks=[...entries].filter(([name])=>name.startsWith("ifc-chunk-"));
const fingerprint=createHash("sha256");
for(const [name,bytes] of [["edition-worker.js",worker] as [string,Uint8Array],...chunks].sort(([a],[b])=>a<b?-1:a>b?1:0)){
  fingerprint.update(name);fingerprint.update(new Uint8Array([0]));fingerprint.update(bytes);
}
const workerVersion=fingerprint.digest("hex").slice(0,16);`;
 input=once(input,old,next);
 input=once(input,'const html = Buffer.from(sourceHtml.replace("./loader.js", "./loader.js?v=" + version(loader)));',`assert.equal(sourceHtml.split('<html lang="mul">').length,2);
const html = Buffer.from(sourceHtml.replace('<html lang="mul">','<html lang="mul" data-ifc-worker-version="'+workerVersion+'">').replace("./loader.js", "./loader.js?v=" + version(loader)));`);
 input=once(input,'  ["edition-worker.js", worker],','  ["edition-worker.js", worker],\n  ...chunks,');
 input=once(input,'await mkdir(dirname(output), { recursive: true });','for(const name of assets.keys())assert.ok(join(output,name).length<=256,"IFC asset path exceeds the supported length");\nawait mkdir(dirname(output), { recursive: true });');
 return input;
}
