/** 🔐️ Verifies the pinned bundle and every served component file after source lease release. */
import {readdirSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {browserSupportSha256,bundleSha256,fileSha256,sha,verifyServedSha256} from "./publication-assets";
const root=resolve(import.meta.dir,"../../../../../../.."),plugin=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"),framework=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules");
const load=(p:string)=>import(pathToFileURL(p).href);
const {COMPONENT_RECEIPT_FILE,readComponentReceiptV1}=await load(join(plugin,"🖨️describe/🏷️component-receipt/🟦️.ts"));
const {MODULE_PLUGIN_ROUTE,MODULE_EXTENSION_ROUTE,MODULE_SHARD_DIRECTORY}=await load(join(plugin,"📇️registry/📦️deployment/🟦️.ts"));
const {PREVIEW2_VENDOR_RELATIVE}=await load(join(plugin,"🌐️browser-bundle/🕸️imports/🟦️.ts"));
const {SHARD_WORKER_FILE}=await load(join(plugin,"🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts"));
const {developmentRuntimeRoot}=await load(join(framework,"🧑‍💻dev/♻️activation/🟦️.ts"));
const modules=join(root,".cache/b/p/m/browser/prototype/modules"),generated=join(import.meta.dir,"🗑️generated"),digest=process.env.PROCESS_SOURCE_DIGEST;
if(!digest||!/^sha256:[a-f0-9]{64}$/.test(digest))throw Error("Exact source digest required");
async function files(dir:string,prefix=""):Promise<string[]>{const result:string[]=[];for(const e of readdirSync(dir,{withFileTypes:true})){const n=prefix+e.name;if(e.isDirectory())result.push(...await files(join(dir,e.name),n+"/"));else if(e.isFile())result.push(n);else throw Error("Unexpected bundle entry "+n);}return result;}
for(const [id,directory,variable,route] of [["process","🏭️process","EXPECTED_PROCESS_IDENTITY",MODULE_PLUGIN_ROUTE],["process-extension-robotic","🤖️process-extension-robotic","EXPECTED_ROBOTIC_IDENTITY",MODULE_EXTENSION_ROUTE]] as const){
 const published=join(modules,directory),receipt=readComponentReceiptV1(join(published,COMPONENT_RECEIPT_FILE)),obs=JSON.parse(readFileSync(join(generated,"modwork",id,"provenance.json"),"utf8"));
 if(receipt.pluginId!==id||`${receipt.wasmSha256} ${receipt.provenanceSha256}`!==process.env[variable]||obs.sourceDigest!==digest||obs.publicationSourceDigest!==digest||sha(JSON.stringify(obs))!==receipt.provenanceSha256||obs.wasmSha256!==receipt.wasmSha256||await bundleSha256(published,COMPONENT_RECEIPT_FILE)!==obs.bundleSha256||await browserSupportSha256(join(modules,PREVIEW2_VENDOR_RELATIVE),join(modules,MODULE_SHARD_DIRECTORY,SHARD_WORKER_FILE))!==obs.supportSha256)throw Error(`Publication changed: ${id}`);
 if(process.env.PROCESS_URL){const serving=id==="process"?published:join(developmentRuntimeRoot(root,"process3d","prototype","react"),"extensions",directory);for(const name of await files(published)){const url=new URL(`${route}/${directory}/${name.split("/").map(encodeURIComponent).join("/")}`,process.env.PROCESS_URL);await verifyServedSha256(url,await fileSha256(join(serving,name)));}}
}
console.log("Exact Process and Robotic publication verified");
