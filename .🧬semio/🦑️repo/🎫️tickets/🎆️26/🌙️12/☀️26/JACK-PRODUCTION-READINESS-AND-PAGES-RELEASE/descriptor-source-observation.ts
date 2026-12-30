import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {isAbsolute,join,relative,resolve} from "node:path";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,requireCheckoutSnapshotRootV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

type RecordV1=Readonly<{id:string;command:string;state:string;exitCode:number;startedAtMs:number;finishedAtMs:number}>;
type Evidence=Readonly<{parent:RecordV1;parentLog:string;children:readonly Readonly<{record:RecordV1;log:string}>[];base:string;parentCommand:string}>;
const idPattern="[0-9]{8}T[0-9]{9}Z-[1-9][0-9]{0,9}-[a-z0-9]{6}";
const start=new RegExp("^Run ("+idPattern+"): output and log are kept on this machine in ","u");
const finish=new RegExp("^Run ("+idPattern+") ended with exit code ([0-9]+):","u");
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
function complete(record:RecordV1,command:string){assert.match(record.id,new RegExp("^"+idPattern+"$","u"));assert.equal(record.command,command);assert.equal(record.state,"finished");assert.equal(record.exitCode,0);assert(Number.isSafeInteger(record.startedAtMs)&&Number.isSafeInteger(record.finishedAtMs)&&record.finishedAtMs>=record.startedAtMs);}
/** 🧭️ Selects one completed native descriptor and its unambiguous managed-source observation. */
export function selectDescriptorSourceV1(e:Evidence){
 complete(e.parent,e.parentCommand);assert.equal(e.children.length,1,"One exact descriptor child required");const child=e.children[0]!;complete(child.record,"repo dev browser-describe trinity");assert(child.record.startedAtMs>=e.parent.startedAtMs&&child.record.finishedAtMs<=e.parent.finishedAtMs,"Descriptor timing differs");
 const starts:string[]=[],ends:{id:string;code:number}[]=[];for(const line of e.parentLog.split("\n")){const a=start.exec(line.replace(/\r$/u,"")),b=finish.exec(line.replace(/\r$/u,""));if(a)starts.push(a[1]!);if(b)ends.push({id:b[1]!,code:Number(b[2])});}
 assert.equal(starts.filter(id=>id===child.record.id).length,1,"Descriptor start missing or duplicated");const ended=ends.filter(row=>row.id===child.record.id);assert.equal(ended.length,1,"Descriptor finish missing or duplicated");assert.equal(ended[0]!.code,0);
 const sources=[...child.log.matchAll(/^\[snapshot\] source root (.+) digest ([a-f0-9]{64})$/gmu)],summaries=[...child.log.matchAll(/^components describe: 1 component\(s\) described from release bytes; report (.+)$/gmu)];assert.equal(sources.length,1,"One descriptor source line required");assert.equal(summaries.length,1,"One descriptor completion summary required");assert(sources[0]!.index!<summaries[0]!.index!,"Descriptor completion precedes source");const root=sources[0]![1]!,digest=sources[0]![2]!,report=summaries[0]![1]!;assert(isAbsolute(root)&&resolve(root)===root&&isAbsolute(e.base)&&resolve(e.base)===e.base);assert.equal(root,join(e.base,checkoutSnapshotIdV1(digest)),"Descriptor checkout root differs");assert(isAbsolute(report)&&resolve(report)===report,"Canonical descriptor report required");
 return Object.freeze({parentRunId:e.parent.id,descriptorRunId:child.record.id,sourceRoot:root,sourceSnapshotDigest:digest,report});
}

/** 📋️ Rechecks the exact parent and descriptor records around checkout-receipt verification. */
export async function collectDescriptorSourceV1(input:Readonly<{workspace:string;runRoot:string;parentId:string;parentCommand:string;base:string}>,verify:typeof requireCheckoutSnapshotRootV1=requireCheckoutSnapshotRootV1){
 const {workspace,runRoot,parentId,parentCommand,base}=input;assert.match(parentId,new RegExp("^"+idPattern+"$","u"));
 const run=async(id:string)=>{const dir=join(runRoot,id),record=await readFile(join(dir,"run.json")),log=await readFile(join(dir,"output.log"));return {dir,recordBytes:record,logBytes:log,record:JSON.parse(record.toString("utf8")) as RecordV1,log:log.toString("utf8")};};
 const parent=await run(parentId);complete(parent.record,parentCommand);const ids=[...parent.log.matchAll(new RegExp("^Run ("+idPattern+"): output and log are kept on this machine in ","gmu"))].map(row=>row[1]!);assert(ids.length<=512&&new Set(ids).size===ids.length,"Finite distinct child runs required");const children=[];for(const id of ids){const bytes=await readFile(join(runRoot,id,"run.json")),record=JSON.parse(bytes.toString("utf8")) as RecordV1;assert.equal(record.id,id);if(record.command==="repo dev browser-describe trinity"){const child=await run(id);assert.equal(hash(child.recordBytes),hash(bytes),"Run record changed");children.push(child);}}
 const result=selectDescriptorSourceV1({parent:parent.record,parentLog:parent.log,children,base,parentCommand});const proof=await verify(result.sourceRoot,workspace);assert.equal(proof.digest,result.sourceSnapshotDigest);
 for(const row of [parent,...children]){assert.equal(hash(await readFile(join(row.dir,"run.json"))),hash(row.recordBytes),"Run record changed");assert.equal(hash(await readFile(join(row.dir,"output.log"))),hash(row.logBytes),"Run log changed");}
 return Object.freeze({schema:"semio.jack.descriptor-source-observation/v1",...result,workspace,checkoutVerification:"receipt-and-ledger-only",modelBinding:"not-established",parentRecordSha256:hash(parent.recordBytes),parentLogSha256:hash(parent.logBytes),descriptorRecordSha256:hash(children[0]!.recordBytes),descriptorLogSha256:hash(children[0]!.logBytes)});
}
async function main(){
 const [parentId,...extra]=process.argv.slice(2);assert(parentId&&extra.length===0);const workspace=resolve(import.meta.dirname,"../../../../../../.."),scoped=relative(workspace,join(import.meta.dirname,"land-native-publication-after-current.ts")),parentCommand=Buffer.from("repo tools exec --light bun -- "+scoped).subarray(0,200).toString();
 console.log(JSON.stringify(await collectDescriptorSourceV1({workspace,runRoot:join(workspace,".cache/f/runs"),parentId,parentCommand,base:checkoutSnapshotBaseV1(workspace)})));
}
if(import.meta.main)await main();
