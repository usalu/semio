import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,open,readFile,rm,symlink,writeFile} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import {RECOVERY_CHECKPOINT_LABEL_V1,recoveryCheckpointTextV1,verifyRecoveryCheckpointV1,verifyRecoverySnapshotV1,verifyRecoverySnapshotCursorsV1,verifyRecoveryCutEvidenceV1,verifyRecoveryCatchupEvidenceV1,verifyRecoveryReceiveScopeV1,verifyRecoveryStageScopeV1,type RecoveryCheckpointV1,type RecoveryExpectationV1} from "./recovery-checkpoint.ts";

const {ensureFleetIdentityV1,fleetIdentityDirectoryV1,signFleetDocumentV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));
const cases=JSON.parse(await readFile(join(import.meta.dir,"recovery-checkpoint-cases.json"),"utf8"));
const root=await mkdtemp(join(import.meta.dir,"🗑️generated","cut-auth-"));

function change(object:any,operation:{op:string;path:string;value?:unknown}):void{
 const keys=operation.path.split("/").slice(1).map(key=>key.replace(/~1/g,"/").replace(/~0/g,"~")),property=keys.pop()!;
 const parent=keys.reduce((value,key)=>value[key],object);
 if(operation.op==="remove")delete parent[property];
 else if(operation.op==="set")parent[property]=structuredClone(operation.value);
 else throw Error("Unknown fixture change");
}

try{
 const identity=join(root,"authority"),backup=join(root,"other"),now=cases.baseline.expected.nowMs;
 for(const path of [identity,backup]){
  const privateDir=relative(root,fleetIdentityDirectoryV1(path));
  assert(privateDir&&!privateDir.startsWith(".."));
 }
 const first=await ensureFleetIdentityV1({root:identity,originId:cases.baseline.expected.authority,group:cases.baseline.expected.group,now});
 const second=await ensureFleetIdentityV1({root:backup,originId:cases.baseline.expected.authority,group:cases.baseline.expected.group,now});
 const trustedKey=first.registration.keys.admin!;
 const ledger=join(root,"claims");
 await mkdir(ledger,{mode:0o700});
 function signed(row:RecoveryCheckpointV1,label=RECOVERY_CHECKPOINT_LABEL_V1,role="admin"):string{
  const result=signFleetDocumentV1(identity,role,label,recoveryCheckpointTextV1(row));
  assert(result?.signature);
  return result.signature;
 }
 function expected(value:any):RecoveryExpectationV1{
  const {roster,...fields}=value;
  return {...fields,requiredOrigins:roster,authorityKey:trustedKey,maximumAgeMs:30000};
 }
 const claimDisk=async(key:string,expires:number):Promise<boolean>=>{
  assert.match(key,/^[a-f0-9]{64}$/u);
  try{
   const file=await open(join(ledger,key),"wx",0o600);
   try{await file.writeFile(JSON.stringify({version:1,expiresAtMs:expires}));await file.sync();}finally{await file.close();}
   return true;
  }catch(error){if((error as NodeJS.ErrnoException).code==="EEXIST")return false;throw error;}
 };
 for(const test of cases.cases){
  const scenario=structuredClone(cases.baseline);
  for(const operation of test.changes)change(scenario,operation);
  const check=await verifyRecoveryCheckpointV1(JSON.stringify(scenario.document),signed(scenario.document),expected(scenario.expected),async()=>!scenario.expected.usedNonces.includes(scenario.document.nonce),()=>scenario.expected.nowMs);
  assert.equal(check.ok,test.accepted,test.name+" "+JSON.stringify(check));
 }
 const companionVectors=JSON.parse(await readFile(join(import.meta.dir,"checkpoint-companions-cases.json"),"utf8"));
 const populated=companionVectors.baseline.document as RecoveryCheckpointV1;
 const {companions:ignoredCompanions,...withoutCompanions}=populated;
 assert(ignoredCompanions?.length);
 assert.equal(createHash("sha256").update(recoveryCheckpointTextV1(populated)).digest("hex"),companionVectors.signatureVectors.orderedSha256);
 assert.equal(createHash("sha256").update(recoveryCheckpointTextV1(withoutCompanions)).digest("hex"),companionVectors.signatureVectors.absentSha256);
 const verifyCompanionVector=async(candidate:RecoveryCheckpointV1,roster:string[],accepted:boolean,name:string)=>{
  const {group,authority,origin,ownerGeneration,rosterEpoch,policyDigest,nonce,issuedAtMs}=candidate;
  const signature=signed(candidate.companions!==undefined&&!Array.isArray(candidate.companions)?populated:candidate);
  const check=await verifyRecoveryCheckpointV1(JSON.stringify(candidate),signature,{group,authority,origin,ownerGeneration,rosterEpoch,policyDigest,nonce,authorityKey:trustedKey,requiredOrigins:roster,maximumAgeMs:30000},async()=>true,()=>issuedAtMs+1);
  assert.equal(check.ok,accepted,name+" "+JSON.stringify(check));
 };
 for(const test of companionVectors.cases){
  const scenario=structuredClone(companionVectors.baseline);
  for(const operation of test.changes){
   if(operation.op==="copy"){
    const value=operation.from.split("/").slice(1).reduce((current:any,key:string)=>current[key],scenario);
    change(scenario,{op:"set",path:operation.path,value});
   }else change(scenario,operation);
  }
  await verifyCompanionVector(scenario.document,scenario.roster,test.valid,test.name);
  if(test.name==="multiple-origin-order")assert.equal(createHash("sha256").update(recoveryCheckpointTextV1(scenario.document)).digest("hex"),companionVectors.signatureVectors.multiOriginSha256);
 }
 for(const test of companionVectors.limits){
  const {document,roster}=structuredClone(companionVectors.baseline);
  document.companions=Array.from({length:test.count},(_,index)=>({origin:"g1-m10",segment:String(index).padStart(12,"0")+".jsonl",bytes:test.bytesEach,sha256:"a".repeat(64),disposition:"preserve"}));
  await verifyCompanionVector(document,roster,test.valid,test.name);
 }
 const doc=cases.baseline.document as RecoveryCheckpointV1,raw=JSON.stringify(doc),sig=signed(doc),input=expected(cases.baseline.expected);
 for(const [text,signature,authorityKey] of [
  [JSON.stringify({...doc,snapshot:{...doc.snapshot,bytes:doc.snapshot.bytes+1}}),sig,trustedKey],
  [raw,signed(doc,"retained-rust-worker-request-v1"),trustedKey],
  [raw,signed(doc,RECOVERY_CHECKPOINT_LABEL_V1,"worker"),trustedKey],
  [raw,sig,second.registration.keys.admin],
  [raw,sig+"\n",trustedKey],
  [JSON.stringify({...doc,heads:{...doc.heads,"g1-m10":{...doc.heads["g1-m10"],segmentSha256:"d".repeat(64)}}}),sig,trustedKey],
 ]){
  let claims=0;
  const denied=await verifyRecoveryCheckpointV1(text,signature,{...input,authorityKey},async()=>{claims++;return true;},()=>now);
  assert.equal(denied.ok,false);
  assert.equal(claims,0);
 }
 const duplicates=await Promise.all([0,1].map(()=>verifyRecoveryCheckpointV1(raw,sig,input,claimDisk,()=>now)));
 assert.equal(duplicates.filter(row=>row.ok).length,1);
 assert.equal(duplicates.filter(row=>!row.ok&&row.reason==="replay").length,1);
 const success=duplicates.find(row=>row.ok);
 assert(success?.ok && Object.isFrozen(success.checkpoint.heads["g1-m12"]));
 const receiptId=createHash("sha256").update(JSON.stringify([doc.group,doc.authority,doc.origin,doc.rosterEpoch,doc.nonce])).digest("hex");
 assert.equal(JSON.parse(await readFile(join(ledger,receiptId),"utf8")).expiresAtMs,doc.expiresAtMs);
 let observed=0,claims=0;
 const elapsed=await verifyRecoveryCheckpointV1(raw,sig,input,async()=>{claims++;return true;},()=>observed++?doc.expiresAtMs:now);
 assert.deepEqual(elapsed,{ok:false,reason:"time"});
 assert.equal(claims,0);
 const payload=Buffer.from(JSON.stringify({version:1,manifest:{},cursors:{}}));
 const file=join(root,"snapshot.json");
 const snapshotDoc={...doc,snapshot:{sha256:createHash("sha256").update(payload).digest("hex"),bytes:payload.length}};
 let readingAt=now;
 const snapshotReceipt=await verifyRecoveryCheckpointV1(JSON.stringify(snapshotDoc),signed(snapshotDoc),input,async()=>true,()=>readingAt);
 assert(snapshotReceipt.ok);
 const snapshot=snapshotReceipt.checkpoint,live=new AbortController().signal;
 await writeFile(file,payload);
 assert.equal(await verifyRecoverySnapshotV1(snapshot,file,payload.length,live),true);
 assert.equal(await verifyRecoverySnapshotV1({...snapshot},file,payload.length,live),false);
 assert.equal(await verifyRecoverySnapshotV1(snapshot,file,payload.length-1,live),false);
 assert.equal(await verifyRecoverySnapshotV1(snapshot,file,payload.length,AbortSignal.abort()),false);
 const alternate=Buffer.from(payload);
 alternate[0]^=1;
 await writeFile(file,alternate);
 assert.equal(await verifyRecoverySnapshotV1(snapshot,file,payload.length,live),false);
 await writeFile(file,payload.subarray(1));
 assert.equal(await verifyRecoverySnapshotV1(snapshot,file,payload.length,live),false);
 await writeFile(file,Buffer.concat([payload,Buffer.of(0)]));
 assert.equal(await verifyRecoverySnapshotV1(snapshot,file,payload.length,live),false);
 await writeFile(file,payload);
 const link=join(root,"linked-snapshot");
 await symlink(file,link);
 assert.equal(await verifyRecoverySnapshotV1(snapshot,link,payload.length,live),false);
 readingAt=snapshot.expiresAtMs;
 assert.equal(await verifyRecoverySnapshotV1(snapshot,file,payload.length,live),false);
 const cursorCases=JSON.parse(await readFile(join(import.meta.dir,"recovery-snapshot-cursor-cases.json"),"utf8"));
 for(const [index,fixture] of cursorCases.entries()){
  const data=Buffer.from(fixture.wire);
  const nonce=(index+1).toString(16).padStart(32,"0");
  const bounded={...doc,nonce,snapshot:{sha256:createHash("sha256").update(data).digest("hex"),bytes:data.length}};
  const checkpoint=await verifyRecoveryCheckpointV1(JSON.stringify(bounded),signed(bounded),{...input,nonce},claimDisk,()=>now);
  assert(checkpoint.ok,fixture.name);
  await writeFile(file,data);
  assert.equal(await verifyRecoverySnapshotCursorsV1(checkpoint.checkpoint,file,data.length,live),fixture.accepted,fixture.name);
  if(fixture.accepted){
   await writeFile(file,fixture.wire.replace('"manifest":{}','"manifest":[]'));
   assert.equal(await verifyRecoverySnapshotCursorsV1(checkpoint.checkpoint,file,data.length,live),false);
  }
 }
 const journalStore=join(root,"store"),origins=join(journalStore,"v1","origins"),peer=join(origins,"g1-m10"),empty=join(origins,"g1-m12");
 const peerSegments=join(peer,"segments");
 await mkdir(peerSegments,{recursive:true});
 await mkdir(empty);
 const journalPath=join(peerSegments,"000000000031.jsonl"),headPath=join(peer,"head.json"),signedSnapshot=join(root,"signed-snapshot.json");
 const eventHlc="1798340000000-000001-g1-m10";
 const sha=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
 const payloadLine=JSON.stringify({version:1,hlc:eventHlc,operation:"delete",path:"item",base:null})+"\n";
 const headFields={segment:31,bytes:Buffer.byteLength(payloadLine),events:1,hlc:eventHlc};
 const headRaw=JSON.stringify({version:1,...headFields})+"\n";
 const snapshotRaw=JSON.stringify({
  version:1,hlc:eventHlc,manifest:{item:{hlc:eventHlc,operation:"delete"}},
  cursors:{"g1-m10":{segment:31,bytes:headFields.bytes},"g1-m12":{segment:0,bytes:0}},
 });
 const cut={...doc,nonce:"e".repeat(32),heads:{
  "g1-m10":{kind:"head" as const,sha256:sha(headRaw),segmentSha256:sha(payloadLine),...headFields},
  "g1-m12":{kind:"empty" as const},
 },snapshot:{sha256:sha(snapshotRaw),bytes:Buffer.byteLength(snapshotRaw)}};
 const admitted=await verifyRecoveryCheckpointV1(JSON.stringify(cut),signed(cut),{...input,nonce:cut.nonce},claimDisk,()=>now);
 assert(admitted.ok);
 await writeFile(signedSnapshot,snapshotRaw);
 await writeFile(headPath,headRaw);
 await writeFile(journalPath,payloadLine);
 const checkCut=()=>verifyRecoveryCutEvidenceV1(admitted.checkpoint,signedSnapshot,journalStore,cut.snapshot.bytes,live);
 assert.equal(await checkCut(),true);
 await writeFile(headPath,headRaw.replace('"bytes":','"bytes" :'));
 assert.equal(await checkCut(),false);
 await writeFile(headPath,headRaw);
 await writeFile(journalPath,payloadLine.replace('"item"','"peer"'));
 assert.equal(await checkCut(),false);
 await writeFile(journalPath,payloadLine+"\n");
 assert.equal(await checkCut(),false);
 await writeFile(journalPath,payloadLine.slice(0,-1));
 assert.equal(await checkCut(),false);
 await writeFile(journalPath,payloadLine);
 await mkdir(join(empty,"segments"));
 await writeFile(join(empty,"segments","000000000000.jsonl"),"unpublished residue\n");
 assert.equal(await checkCut(),false);


 const binaryCompanion=Buffer.from("00051607000200004d6163204f53205820202020202020200000","hex");
 const companionPath=join(peerSegments,"._000000000031.jsonl");
 const companion={origin:"g1-m10",segment:"000000000031.jsonl",bytes:binaryCompanion.length,sha256:createHash("sha256").update(binaryCompanion).digest("hex"),disposition:"preserve" as const};
 const withCompanion={...cut,nonce:"d".repeat(32),companions:[companion]};
 await rm(join(empty,"segments"),{recursive:true});
 await writeFile(companionPath,binaryCompanion);
 assert.equal(await checkCut(),false);
 const signedCompanion=signed(withCompanion);
 const changedCompanion={...withCompanion,companions:[{...companion,sha256:"c".repeat(64)}]};
 assert.deepEqual(await verifyRecoveryCheckpointV1(JSON.stringify(changedCompanion),signedCompanion,{...input,nonce:withCompanion.nonce},claimDisk,()=>now),{ok:false,reason:"authority"});
 const admittedSidecar=await verifyRecoveryCheckpointV1(JSON.stringify(withCompanion),signedCompanion,{...input,nonce:withCompanion.nonce},claimDisk,()=>now);
 assert(admittedSidecar.ok,JSON.stringify(admittedSidecar));
 const checkSidecar=()=>verifyRecoveryCutEvidenceV1(admittedSidecar.checkpoint,signedSnapshot,journalStore,cut.snapshot.bytes,live);
 assert.equal(await checkSidecar(),true);
 assert.deepEqual(await readFile(companionPath),binaryCompanion);
 const modified=Buffer.from(binaryCompanion);
 modified[12]^=1;
 await writeFile(companionPath,modified);
 assert.equal(await checkSidecar(),false);
 await rm(companionPath);
 assert.equal(await checkSidecar(),false);
 await writeFile(companionPath,binaryCompanion);
 const extraCompanion=join(peerSegments,"._000000000030.jsonl");
 await writeFile(extraCompanion,binaryCompanion);
 assert.equal(await checkSidecar(),false);
 await rm(extraCompanion);
 for(const companions of [[companion,companion],[{...companion,origin:"g1-m12"}],[{...companion,segment:"000000000032.jsonl"}]]){
  const invalid={...withCompanion,nonce:"c".repeat(32),companions};
  assert.deepEqual(await verifyRecoveryCheckpointV1(JSON.stringify(invalid),signed(invalid),{...input,nonce:invalid.nonce},claimDisk,()=>now),{ok:false,reason:"head"});
 }
 await rm(companionPath);

 const earlierPath=join(peerSegments,"000000000030.jsonl");
 const earlierRaw=payloadLine+payloadLine;
 await writeFile(earlierPath,earlierRaw);
 const baseSha256="b".repeat(64),starts={"g1-m10":{segment:30,bytes:Buffer.byteLength(payloadLine)},"g1-m12":{segment:0,bytes:0}};
 const caught={...cut,nonce:"b".repeat(32),catchup:{baseSha256,origins:{
  "g1-m10":{start:starts["g1-m10"],earlier:[{segment:30,bytes:Buffer.byteLength(earlierRaw),sha256:sha(earlierRaw)}]},
  "g1-m12":{start:starts["g1-m12"],earlier:[]},
 }}};
 const catchupInput={...input,nonce:caught.nonce,catchup:{baseSha256,starts}};
 const signature=signed(caught);
 const verifyClaim=(row:typeof caught,expect=catchupInput,proof=signature)=>verifyRecoveryCheckpointV1(JSON.stringify(row),proof,expect,async()=>true,()=>now);
 const held=await verifyClaim(caught);
 assert(held.ok,JSON.stringify(held));
 const checkEarlier=()=>verifyRecoveryCatchupEvidenceV1(held.checkpoint,signedSnapshot,journalStore,cut.snapshot.bytes,live);
 assert.equal(await verifyRecoveryCatchupEvidenceV1(admitted.checkpoint,signedSnapshot,journalStore,cut.snapshot.bytes,live),false);
 assert.equal(await checkEarlier(),true);
 const readScope=(paths:string[],checkpoint=held.checkpoint)=>verifyRecoveryReceiveScopeV1(checkpoint,signedSnapshot,journalStore,cut.snapshot.bytes,paths,live);
 const stageScope=(paths:string[],protectedPaths:string[],digest=createHash("sha256").update(JSON.stringify(protectedPaths)).digest("hex"))=>
  verifyRecoveryStageScopeV1(held.checkpoint,signedSnapshot,journalStore,cut.snapshot.bytes,paths,protectedPaths,digest,live);
 assert.deepEqual(await stageScope(["item"],["elsewhere",".git/index"]),{item:{hlc:eventHlc,operation:"delete"}});
 for(const [paths,protectedPaths] of [[["item"],["ITEM"]],[["item"],["item/child"]],
    [["item/child"],["ITEM"]],[["item"],["../elsewhere"]],[["item"],["elsewhere","elsewhere"]],
    [["item"],[]],[["elsewhere."],["elsewhere"]],[["elsewhere:ads"],["elsewhere"]],[["CON.txt"],["elsewhere"]]]){
  assert.equal(await stageScope(paths!,protectedPaths!),undefined);
 }
 assert.equal(await stageScope(["item"],["elsewhere"],"0".repeat(64)),undefined);
 const realInventories=[
  {file:process.argv[2],paths:906,pin:"50370a31cd071b95c9e4a98ab60a58df0a44f7f4f73bdb06881dbbd8649e56df"},
  {file:process.argv[3],paths:1021,pin:"80524156eaf67efdac7079e3a7056fbed527e5af4a553a964605ace5d8e26b15"},
  {file:process.argv[4],paths:1375,pin:process.argv[5]},
  {file:process.argv[6],paths:2545,pin:"a7735bd2a0ad02646eea529c08418d1d1b0a6f2cbb7250789be27c3b399856f3"},
 ];
 let previousInventory:string[]=[];
 const verifiedInventories:number[]=[];
 for(const {file,paths,pin} of realInventories){
  if(file===undefined)break;
  assert(typeof pin==="string"&&/^[0-9a-f]{64}$/u.test(pin));
  const inventory=JSON.parse(await readFile(file,"utf8")) as string[];
  assert.equal(inventory.length,paths);
  assert.equal(createHash("sha256").update(JSON.stringify(inventory)).digest("hex"),pin);
  const updated=new Set(inventory),previous=new Set(previousInventory);
  assert(previousInventory.every(path=>updated.has(path)));
  const additions=inventory.filter(path=>!previous.has(path));
  assert.equal(additions.length,paths-previousInventory.length);
  for(const path of additions)assert.equal(await stageScope([path],inventory,pin),undefined);
  assert.deepEqual(await stageScope(["item"],inventory,pin),{item:{hlc:eventHlc,operation:"delete"}});
  assert.equal(await stageScope(["item"],previousInventory.length===0?inventory.slice(1):previousInventory,pin),undefined);
  if(previousInventory.length===0){
   const heldPath=inventory.find(path=>path.startsWith("🧰"));
   assert(heldPath);
   assert.equal(await stageScope([heldPath.split("/").slice(0,2).join("/")],inventory,pin),undefined);
  }
  verifiedInventories.push(paths);
  previousInventory=inventory;
 }
 const projected=await readScope(["item","absent"]);
 assert(projected&&Object.isFrozen(projected)&&Object.isFrozen(projected.item));
 assert.deepEqual(projected,{absent:null,item:{hlc:eventHlc,operation:"delete"}});
 assert.equal(await readScope(["item"],admitted.checkpoint),undefined);
 for(const paths of [[],["item","item"],[".git/index"],["a/.git/HEAD"],[".cache/f/index"],["../item"],["a/._field"]]){
  assert.equal(await readScope(paths),undefined);
 }
 await writeFile(earlierPath,earlierRaw.replace("item","peer"));
 assert.equal(await checkEarlier(),false);
 await rm(earlierPath);
 assert.equal(await checkEarlier(),false);
 await writeFile(earlierPath,earlierRaw);
 assert.deepEqual(await verifyClaim(caught,{...catchupInput,catchup:{baseSha256:"a".repeat(64),starts}}),{ok:false,reason:"binding"});
 assert.deepEqual(await verifyClaim(caught,{...catchupInput,catchup:{baseSha256,starts:{...starts,"g1-m10":{segment:30,bytes:0}}}}),{ok:false,reason:"binding"});
 const changedEarlier=structuredClone(caught);
 changedEarlier.catchup.origins["g1-m10"].earlier[0]!.sha256="e".repeat(64);
 assert.deepEqual(await verifyClaim(changedEarlier),{ok:false,reason:"authority"});
 const gap=structuredClone(caught);
 gap.catchup.origins["g1-m10"].earlier=[];
 assert.deepEqual(await verifyClaim(gap,catchupInput,signed(gap)),{ok:false,reason:"catchup"});
 const badAnchor=structuredClone(caught);
 badAnchor.catchup.origins["g1-m10"].start.bytes--;
 const misaligned=await verifyClaim(badAnchor,{...catchupInput,catchup:{baseSha256,starts:{...starts,"g1-m10":badAnchor.catchup.origins["g1-m10"].start}}},signed(badAnchor));
 assert(misaligned.ok);
 assert.equal(await verifyRecoveryCatchupEvidenceV1(misaligned.checkpoint,signedSnapshot,journalStore,cut.snapshot.bytes,live),false);
 await rm(earlierPath);
 const fullOrigins=[...Array.from({length:22},(_,index)=>"g1-m"+String(index+1).padStart(2,"0")),"g1-server"];
 const fullStore=join(root,"full-store"),fullRoot=join(fullStore,"v1","origins"),fullSnapshot=join(root,"full-snapshot.json");
 const fullHeads:RecoveryCheckpointV1["heads"]={};
 const fullCursors:Record<string,{segment:number;bytes:number}>={};
 const fullStarts:Record<string,{segment:number;bytes:number}>={};
 const fullWindows:Record<string,{start:{segment:number;bytes:number};earlier:{segment:number;bytes:number;sha256:string}[]}>={};
 const fullCompanions:typeof companion[]=[];
 const companionOrigins=new Set(["g1-m03","g1-m07","g1-m10","g1-m11","g1-m14","g1-m15","g1-m16","g1-m18","g1-m21","g1-m22"]);
 await mkdir(fullRoot,{recursive:true});
 for(const origin of fullOrigins){
  const originRoot=join(fullRoot,origin);
  await mkdir(originRoot);
  if(origin==="g1-m09"){
   fullHeads[origin]={kind:"empty"};
   fullCursors[origin]={segment:0,bytes:0};
   fullStarts[origin]=fullCursors[origin];
   fullWindows[origin]={start:fullStarts[origin]!,earlier:[]};
   continue;
  }
  const hlc="1798340000000-000001-"+origin;
  const event=JSON.stringify({version:1,hlc,operation:"delete",path:origin,base:null})+"\n";
  const terminal=origin==="g1-server"?31:1;
  const earlierCount=origin==="g1-server"?24:["g1-m10","g1-m15"].includes(origin)?1:0;
  const extent={segment:terminal,bytes:Buffer.byteLength(event),events:1,hlc};
  const head=JSON.stringify({version:1,...extent})+"\n";
  const segments=join(originRoot,"segments");
  await mkdir(segments);
  await writeFile(join(segments,String(terminal).padStart(12,"0")+".jsonl"),event);
  const start={segment:terminal-earlierCount,bytes:extent.bytes};
  const earlier=[];
  for(let segment=start.segment;segment<terminal;segment++){
   await writeFile(join(segments,String(segment).padStart(12,"0")+".jsonl"),event);
   earlier.push({segment,bytes:extent.bytes,sha256:sha(event)});
  }
  fullStarts[origin]=start;
  fullWindows[origin]={start,earlier};
  await writeFile(join(originRoot,"head.json"),head);
  fullHeads[origin]={kind:"head",sha256:sha(head),segmentSha256:sha(event),...extent};
  fullCursors[origin]={segment:extent.segment,bytes:extent.bytes};
  if(companionOrigins.has(origin)){
   const content=Buffer.alloc(4096);
   binaryCompanion.copy(content);
   content.writeUInt16BE(2,24);
   for(const [index,id,offset,length] of [[0,9,50,32],[1,2,4096,0]]){
    const at=26+12*index;
    content.writeUInt32BE(id,at);
    content.writeUInt32BE(offset,at+4);
    content.writeUInt32BE(length,at+8);
   }
   content[80]=fullCompanions.length;
   await writeFile(join(segments,"._000000000001.jsonl"),content);
   fullCompanions.push({origin,segment:"000000000001.jsonl",bytes:content.length,sha256:createHash("sha256").update(content).digest("hex"),disposition:"preserve"});
  }
 }
 const fullRaw=JSON.stringify({version:1,hlc:"1798340000000-000001-g1-server",manifest:{},cursors:fullCursors});
 await writeFile(fullSnapshot,fullRaw);
 const fullCut={...doc,nonce:"f".repeat(32),heads:fullHeads,companions:fullCompanions,catchup:{baseSha256,origins:fullWindows},snapshot:{sha256:sha(fullRaw),bytes:Buffer.byteLength(fullRaw)}};
 assert.equal(signed(fullCut),signed({...fullCut,companions:[...fullCompanions].reverse()}));
 const fullAdmission=await verifyRecoveryCheckpointV1(JSON.stringify(fullCut),signed(fullCut),{...input,nonce:fullCut.nonce,requiredOrigins:fullOrigins,catchup:{baseSha256,starts:fullStarts}},claimDisk,()=>now);
 assert(fullAdmission.ok,JSON.stringify(fullAdmission));
 const checkFullCut=()=>verifyRecoveryCatchupEvidenceV1(fullAdmission.checkpoint,fullSnapshot,fullStore,fullCut.snapshot.bytes,live);
 assert.equal(await checkFullCut(),true);
 const lostEarlier=join(fullRoot,"g1-server","segments","000000000014.jsonl"),preservedEarlier=await readFile(lostEarlier);
 await rm(lostEarlier);
 assert.equal(await checkFullCut(),false);
 await writeFile(lostEarlier,preservedEarlier);
 await rm(join(fullRoot,"g1-m09"),{recursive:true});
 assert.equal(await checkFullCut(),false);
 console.log(JSON.stringify({fixtureCases:cases.cases.length,cryptoRejects:6,exclusiveReplaySuccess:1,expiredBeforeClaim:true,snapshotCases:9,cursorCases:cursorCases.length,cutEvidenceCases:13,companionBindingCases:4,companionVectors:companionVectors.cases.length,companionBudgetCases:companionVectors.limits.length,catchupEvidenceCases:6,receiveScopeCases:9,stageScopeCases:11,realProtectedPaths:verifiedInventories[0]??0,expandedProtectedPaths:verifiedInventories[1]??0,completeProtectedPaths:verifiedInventories[2]??0,currentProtectedPaths:verifiedInventories[3]??0,catchupBindingCases:4,fullRoster:fullOrigins.length,fullCompanions:fullCompanions.length,fullEarlierSegments:Object.values(fullWindows).reduce((n,window)=>n+window.earlier.length,0)}));
}finally{await rm(root,{force:true,recursive:true});}
