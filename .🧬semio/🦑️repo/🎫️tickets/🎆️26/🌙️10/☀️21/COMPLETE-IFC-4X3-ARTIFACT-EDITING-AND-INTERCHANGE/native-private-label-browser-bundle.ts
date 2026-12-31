/** 📦 Builds only the guarded virtual session and worker into ticket-generated browser assets. */
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {labelSessionOverlayV1} from "./native-private-label-session-overlay";
import {labelWorkerOverlayV1} from "./native-private-label-worker";
import {labelRetentionOverlayV1} from "./native-private-label-retention";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards"),session=resolve(root,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition.ts"),worker=resolve(root,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts"),owner=resolve(root,"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),out=resolve(import.meta.dirname,"🗑️generated/held-label-browser");
const updates=new Map([[session,labelSessionOverlayV1(readFileSync(session,"utf8"))],[worker,labelWorkerOverlayV1(readFileSync(worker,"utf8"))],[owner,labelRetentionOverlayV1(readFileSync(owner,"utf8"))]]);
mkdirSync(out,{recursive:true});
const result=await Bun.build({entrypoints:[session,worker],outdir:out,target:"browser",format:"esm",naming:"[name].[ext]",plugins:[{name:"virtual-held-label",setup(build){for(const [path,contents] of updates)build.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}]});
if(!result.success)throw Error(result.logs.map(String).join("\n"));
writeFileSync(resolve(out,"index.html"),'<!doctype html><html data-ifc-worker-version="0123456789abcdef"><head><meta charset="utf-8"><title>IFC held label test</title></head><body></body></html>');
console.log(JSON.stringify({success:true,outputs:result.outputs.map(x=>({path:x.path,size:x.size}))}));
