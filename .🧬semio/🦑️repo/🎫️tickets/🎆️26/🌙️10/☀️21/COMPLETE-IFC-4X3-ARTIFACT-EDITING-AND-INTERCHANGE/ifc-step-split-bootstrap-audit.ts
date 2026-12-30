/** 📦 Authenticate a diagnostic two-pass ESM-split standalone package. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,mkdir,writeFile} from "node:fs/promises";
import {dirname,join,resolve,basename} from "node:path";
import {app,html,build,updates as originalUpdates} from "./ifc-step-worker-preview-portable.ts";
import {splitEditionSource} from "./ifc-step-split-version-overlay.ts";
const updates=new Map(originalUpdates),edition=resolve(dirname(app),"edition.ts");
updates.set(edition,splitEditionSource(updates.get(edition)!));

const output=resolve(process.argv[2]??"");
const generated=resolve(import.meta.dirname,"🗑️generated");
assert.ok(output.startsWith(generated+"/"));
const root=dirname(app),worker=join(root,"edition-worker.ts");
const sha=(value:Uint8Array|string)=>createHash("sha256").update(value).digest("hex");
const plugin={name:"ifc-split-diagnostic",setup(builder:any){
 builder.onLoad({filter:/[.]ts$/},({path}:{path:string})=>{const contents=updates.get(resolve(path));if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)}})
}};
async function compile() {
 const result=await Bun.build({entrypoints:[app,worker],target:"browser",minify:true,splitting:true,naming:{entry:"[name].[ext]",chunk:"ifc-chunk-[hash].[ext]",asset:"[name].[ext]"},plugins:[plugin]});
 assert.ok(result.success,result.logs.join("\n"));const assets=new Map<string,Uint8Array>();
 for(const output of result.outputs){const name=basename(output.path);assert.ok(name==="app.js"||name==="edition-worker.js"||/^ifc-chunk-[a-z0-9]+[.]js$/u.test(name));assert.ok(!assets.has(name));assets.set(name,new Uint8Array(await output.arrayBuffer()))}
 assert.ok(assets.has("app.js")&&assets.has("edition-worker.js"));return assets;
}
const digest=(assets:Map<string,Uint8Array>)=>{const h=createHash("sha256");for(const [name,bytes] of [...assets].filter(([name])=>name!=="app.js").sort(([a],[b])=>a.localeCompare(b))){h.update(name);h.update(new Uint8Array([0]));h.update(bytes)}return h.digest("hex")};
const first=await compile(),version=digest(first).slice(0,16),second=await compile();
assert.equal(digest(second),digest(first),"worker/chunks changed between deterministic builds");
assert.deepEqual([...first.keys()].filter(x=>x!=="app.js").sort(),[...second.keys()].filter(x=>x!=="app.js").sort());
for(const [name,bytes] of first)if(name!=="app.js")assert.equal(sha(second.get(name)!),sha(bytes),name);
const appVersion=sha(second.get("app.js")!).slice(0,16);
const loader=await Bun.build({entrypoints:[join(root,"loader.ts")],target:"browser",minify:true,define:{IFC_APP_VERSION:JSON.stringify(appVersion)}});
assert.ok(loader.success&&loader.outputs.length===1);
const loaderBytes=new Uint8Array(await loader.outputs[0]!.arrayBuffer()),htmlText=await readFile(html,"utf8");
const assets=new Map(second);
assets.set("loader.js",loaderBytes);
assert.equal(htmlText.split('<html lang="mul">').length,2);
assets.set("index.html",Buffer.from(htmlText.replace('<html lang="mul">','<html lang="mul" data-ifc-worker-version="'+version+'">').replace("./loader.js","./loader.js?v="+sha(loaderBytes).slice(0,16))));
assets.set("wall.ifc",new Uint8Array(await readFile(join(root,"../📚️examples/🎬️demo/🏗️.ifc"))));
assets.set("404.html",new Uint8Array(await readFile(join(root,"404.html"))));
assets.set("CNAME",Buffer.from("ifc.semio-tech.com\n"));assets.set(".nojekyll",new Uint8Array());
await mkdir(output);for(const [name,bytes] of assets)await writeFile(join(output,name),bytes,{flag:"wx"});
const files=[...assets].sort(([a],[b])=>a.localeCompare(b)).map(([path,bytes])=>({path,bytes:bytes.byteLength,sha256:sha(bytes)}));
const manifest=JSON.stringify({version:1,build:"ifc-proof-of-concept",files},null,2)+"\n";
await writeFile(output+".manifest.json",manifest,{flag:"wx"});
console.log(JSON.stringify({version,files,manifestSha256:sha(manifest),total:files.reduce((sum,row)=>sum+row.bytes,0)}));
