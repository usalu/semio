import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd(),moduleRoot=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"),digest="c04c0ce37d9c159338152cfabcf1fcdadb8d7b9a3b4af7e7204a58e31bd11630",modules=join(root,".cache/b/p/m/c",digest,"browser/prototype/modules"),directory="🏬️bim";
const load=(path:string)=>import(pathToFileURL(join(moduleRoot,path)).href);
const [{artifactFiles,readArtifactBytesV1},{verifyBrowserReceiptV1},{requireCompletionRosterV1,withPreparedBrowserCompletionsV1},{validateJsonSchemaSubset},schema]=await Promise.all([
 load("🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts"),load("🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts"),load("🏗️build/🧩️driver-stages/📸️plan/🏁️completion/👓️reading/🟦️.ts"),import(pathToFileURL(join(root,"🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts")).href),readFile(join(moduleRoot,"🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧬️schema/🔣️.json"),"utf8").then(JSON.parse)
]);
const control=new AbortController(),completionBytes=await readArtifactBytesV1(join(modules,".c",directory,"completion.json"),16*1024*1024,control.signal),receiptBytes=await readArtifactBytesV1(join(modules,".r",directory,"receipt.json"),16*1024*1024,control.signal),completion=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(completionBytes)),receipt=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(receiptBytes));
if(validateJsonSchemaSubset(schema,completion).length)throw Error("Completion schema refused");
requireCompletionRosterV1(["bim"],[completion],digest,"prototype");
let refused=false;try{await withPreparedBrowserCompletionsV1(root,{} as never,{} as never,{} as never,[{pluginId:"bim",cratePath:completion.cratePath,directoryName:directory}],async()=>{throw Error("forged proof reached body");});}catch(error){if(!(error instanceof Error)||error.message!=="Live prepared component cut required")throw error;refused=true;}if(!refused)throw Error("Forged proof was accepted");
if(createHash("sha256").update(receiptBytes).digest("hex")!==completion.browserReceiptSha256)throw Error("Completion receipt digest differs");
const files=artifactFiles(join(modules,directory)),identity={...receipt.identity,plugin:"bim",package:completion.package,profile:"prototype",sourceCutDigest:digest,owner:completion.cratePath+"/Cargo.toml:browser"};
files.delete(".semio-artifact.json");
if(!await verifyBrowserReceiptV1(files,receipt,identity,control.signal))throw Error("Browser byte receipt refused");
console.log(JSON.stringify({version:1,digest,plugin:completion.plugin,package:completion.package,modelGeneration:completion.modelGeneration,files:files.size,browserReceiptSha256:completion.browserReceiptSha256,forgedProof:"refused",qualified:"unleased byte comparison only"}));
