#!/usr/bin/env repo
import {createHash} from "node:crypto";
import {lstat,readFile} from "node:fs/promises";
import {basename,join,resolve} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotOfV1,holdCheckoutSnapshotV1,readCheckoutSnapshotRowsV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {parseComponentSourcesV1,COMPONENT_SOURCES_FILE} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import {parseComponentReceiptV1,COMPONENT_RECEIPT_FILE} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import {publishedModules,root} from "./guarded-play.ts";
import {alignmentClosureV1,alignmentPinsV1,alignmentReadV1,alignmentSettlerV1,type AlignmentFileV1} from "./align-snapshot-settle.ts";
import plan from "./norm-alignment-pins.json" with {type:"json"};

const args=process.argv.slice(2),owner=Number(args[1]),parent=resolve(args[2]??""),authored=args.slice(3).map(value=>{const at=value.lastIndexOf("=");return {path:value.slice(0,at),sha256:value.slice(at+1)};});
if(args[0]!=="--hold-for"||!Number.isSafeInteger(owner)||owner<2||!args[2]||!authored.length)throw Error("Usage: align-norm-snapshot.ts --hold-for <owner-pid> <parent-snapshot> <authored-path>=<sha256> [...]");
const alive=()=>{try{process.kill(owner,0);return true;}catch{return false;}};
if(!alive()||!checkoutSnapshotOfV1(parent,root))throw Error("A live owner and managed parent snapshot are required");
const controller=new AbortController(),timeout=AbortSignal.timeout(7200000),signal=AbortSignal.any([controller.signal,timeout]);
const stop=()=>controller.abort(Error("Cancelled"));process.once("SIGINT",stop);process.once("SIGTERM",stop);
try{
 await holdCheckoutSnapshotV1(root,basename(parent),process.env,owner);
 await requireCheckoutSnapshotRootV1(parent,root);
 const say=(text:string)=>process.stderr.write(text+"\n"),verify=async(path:string,label:string)=>{const checked=await verifyCheckoutSnapshotV1(path,{signal,onProgress:files=>{if(files%1000===0)say(`${label}: checked ${files} files`);}});if(!checked.ok)throw Error(`${label} snapshot bytes do not match its ledger`);};
 await verify(parent,"Parent");
 const ledger=await readCheckoutSnapshotRowsV1(parent),pins:readonly AlignmentFileV1[]=plan.replacements;
 const energyDependency="✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🏗️assembly/🦀️.rs";
 if(plan.version!==1||pins.some(row=>!row.path.startsWith("🧰️framework/")&&row.path!==energyDependency))throw Error("Invalid alignment plan");
 alignmentPinsV1(pins,ledger,authored);
 const browserRoot=join(root,".cache/b/p/m/browser/release"),active=await publishedModules(browserRoot),selected=plan.components.map(id=>{const matches=active.filter(row=>row.pluginId===id);if(matches.length!==1)throw Error(`Expected one active ${id} receipt`);return matches[0]!;});
 const rosters=new Map<string,Map<string,string|null>>(),evidence=new Map<string,string>();
 for(const module of selected){
  signal.throwIfAborted();
  const sourceText=await readFile(join(module.directory,COMPONENT_SOURCES_FILE),"utf8"),receiptText=await readFile(join(module.directory,COMPONENT_RECEIPT_FILE),"utf8");
  const sources=parseComponentSourcesV1(sourceText),receipt=parseComponentReceiptV1(receiptText);
  if(receipt.sourceTreeDigest!==sources.sourceTreeDigest||receipt.pluginId!==module.pluginId||receipt.wasmSha256!==module.wasmSha256)throw Error(`Unbound component receipt: ${module.pluginId}`);
  const rows=new Map(sources.rows);
  rosters.set(module.pluginId,rows);evidence.set(module.pluginId,createHash("sha256").update(receiptText).update("\0").update(sourceText).digest("hex"));
 }
 for(const pin of pins){const required=pin.path===energyDependency?["norm-energy"]:["norm","norm-eurocode"];for(const id of required)if(!rosters.get(id)?.has(pin.path))throw Error(`Receipt does not include pinned file: ${id} ${pin.path}`);}
 const closure=alignmentClosureV1(ledger,rosters,authored);
 const compare=async(rows:ReadonlyMap<string,string>,directory:string,label:string,aligned:boolean)=>{for(const [path,settled] of closure){signal.throwIfAborted();const hash=aligned?settled:ledger.get(path)??null;if((rows.get(path)??null)!==hash)throw Error(`${label} row mismatch: ${path}`);if(hash===null){try{await lstat(join(directory,...path.split("/")));throw Error(`${label} unexpected source: ${path}`);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}}}};
 await compare(ledger,parent,"Parent",false);
 const verifyAuthored=async(directory:string)=>{for(const row of authored){signal.throwIfAborted();if(createHash("sha256").update(await alignmentReadV1(directory,row.path,signal)).digest("hex")!==row.sha256)throw Error(`Authored file changed: ${row.path}`);}};
 await verifyAuthored(root);
 const snapshot=await captureCheckoutSnapshotV1({workspace:root,signal,fresh:true,onProgress:event=>say(event.text),onEvent:say,settle:alignmentSettlerV1({parent,workspace:root,pins,authored,progress:say})});
 if(!alive())throw Error("Snapshot owner exited before handoff");
 await holdCheckoutSnapshotV1(root,snapshot.id,process.env,owner);
 await requireCheckoutSnapshotRootV1(snapshot.root,root);
 await verify(snapshot.root,"Aligned");
 await compare(await readCheckoutSnapshotRowsV1(snapshot.root),snapshot.root,"Aligned",true);
 await verifyAuthored(snapshot.root);await verifyAuthored(root);
 const latest=await publishedModules(browserRoot);
 if(selected.some(row=>{const current=latest.filter(item=>item.pluginId===row.pluginId);return current.length!==1||current[0]!.wasmSha256!==row.wasmSha256||current[0]!.directory!==row.directory;}))throw Error("Active component receipt changed during capture");
 for(const row of selected){const receiptText=await readFile(join(row.directory,COMPONENT_RECEIPT_FILE),"utf8"),sourceText=await readFile(join(row.directory,COMPONENT_SOURCES_FILE),"utf8");if(createHash("sha256").update(receiptText).update("\0").update(sourceText).digest("hex")!==evidence.get(row.pluginId))throw Error(`Component attestation changed: ${row.pluginId}`);}
 if(!alive())throw Error("Snapshot owner exited during handoff");
 console.log(JSON.stringify({parent,snapshot:snapshot.root,digest:snapshot.digest,owner,components:selected.map(({pluginId,wasmSha256})=>({pluginId,wasmSha256,requiresRebuild:pluginId==="norm",requiresFinalReceiptCheck:true})),retained:pins,authored,sourceRows:closure.size}));
}finally{process.removeListener("SIGINT",stop);process.removeListener("SIGTERM",stop);}
