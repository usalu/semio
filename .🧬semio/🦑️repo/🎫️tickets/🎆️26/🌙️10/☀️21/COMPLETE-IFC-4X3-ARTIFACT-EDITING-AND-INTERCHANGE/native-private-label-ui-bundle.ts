/** 📦 Build one isolated virtual UI probe without touching ordinary assets or registries. */
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {resolve,dirname,basename} from "node:path";
import {labelAppOverlayV1} from "./native-private-label-app-overlay";
import {labelPanelOverlayV1} from "./native-private-label-panel-overlay";
import {labelSessionOverlayV1} from "./native-private-label-session-overlay";
import {labelWorkerOverlayV1} from "./native-private-label-worker";
import {labelRetentionOverlayV1} from "./native-private-label-retention";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards"),prototype=resolve(root,"🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),app=resolve(prototype,"app.ts"),panel=resolve(prototype,"earlier-property-panel.ts"),session=resolve(prototype,"edition.ts"),worker=resolve(prototype,"edition-worker.ts"),owner=resolve(root,"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),out=resolve(import.meta.dirname,"🗑️generated/held-label-ui");
const updates=new Map([[app,labelAppOverlayV1(readFileSync(app,"utf8"))],[panel,labelPanelOverlayV1(readFileSync(panel,"utf8"))],[session,labelSessionOverlayV1(readFileSync(session,"utf8"))],[worker,labelWorkerOverlayV1(readFileSync(worker,"utf8"))],[owner,labelRetentionOverlayV1(readFileSync(owner,"utf8"))]]);
const overrides={name:"held-label-ui",setup(build:any){for(const [path,contents] of updates)build.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}};
const compiled=await Bun.build({entrypoints:[app,worker],target:"browser",minify:true,splitting:true,naming:{entry:"[name].[ext]",chunk:"ifc-chunk-[hash].[ext]"},plugins:[overrides]});
if(!compiled.success)throw Error(compiled.logs.map(String).join("\n"));
const entries=new Map<string,Uint8Array>();for(const file of compiled.outputs)entries.set(basename(file.path),new Uint8Array(await file.arrayBuffer()));
const appBytes=entries.get("app.js"),workerBytes=entries.get("edition-worker.js");if(!appBytes||!workerBytes)throw Error("ifc.label.build");
const hash=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex"),version=hash(workerBytes).slice(0,16),appVersion=hash(appBytes).slice(0,16);
const loader=await Bun.build({entrypoints:[resolve(prototype,"loader.ts")],target:"browser",minify:true,naming:"loader.js",define:{IFC_APP_VERSION:JSON.stringify(appVersion)}});if(!loader.success||loader.outputs.length!==1)throw Error("ifc.label.loader");
let html=readFileSync(resolve(prototype,"index.html"),"utf8");if(html.split('<html lang="mul">').length!==2)throw Error("ifc.label.html");html=html.replace('<html lang="mul">','<html lang="mul" data-ifc-worker-version="'+version+'">');
mkdirSync(out,{recursive:true});for(const [name,bytes] of entries){const file=resolve(out,name);if(file.length>256)throw Error("ifc.label.path");writeFileSync(file,bytes)}
writeFileSync(resolve(out,"loader.js"),new Uint8Array(await loader.outputs[0]!.arrayBuffer()));writeFileSync(resolve(out,"index.html"),html);
console.log(JSON.stringify({version,appVersion,files:entries.size+2}));
