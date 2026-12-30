/** 📦 Compare lazy and shared module bundle sizes without installing assets. */
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {updates,app} from "./ifc-step-worker-preview-portable.ts";
import {geometry} from "./ifc-step-geometry-ownership-overlay.ts";
const worker=resolve(dirname(app),"edition-worker.ts"),entry=resolve(import.meta.dirname,"ifc-step-lazy-worker-probe-entry.ts");
const plugin={name:"ifc-bundle-audit",setup(builder:any){
 builder.onResolve({filter:/^ifc-geometry-probe$/},()=>({path:geometry}));
 builder.onLoad({filter:/[.]ts$/},({path}:{path:string})=>{const contents=updates.get(resolve(path));if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(path)}})
}};
const one=await Bun.build({entrypoints:[entry],target:"browser",minify:true,plugins:[plugin]});
if(!one.success)throw Error(one.logs.join("\n"));
const multi=await Bun.build({entrypoints:[app,worker],target:"browser",minify:true,splitting:true,plugins:[plugin],define:{IFC_WORKER_VERSION:'"audit"'}});
if(!multi.success)throw Error(multi.logs.join("\n"));
const rows=async(outputs:typeof multi.outputs)=>Promise.all(outputs.map(async output=>({path:output.path,kind:output.kind,bytes:(await output.arrayBuffer()).byteLength})));
const baseline=resolve(import.meta.dirname,"🗑️generated/r283-a");
console.log(JSON.stringify({baseline:{app:readFileSync(resolve(baseline,"app.js")).byteLength,editionWorker:readFileSync(resolve(baseline,"edition-worker.js")).byteLength},lazy:await rows(one.outputs),sharedSplit:await rows(multi.outputs)}));
