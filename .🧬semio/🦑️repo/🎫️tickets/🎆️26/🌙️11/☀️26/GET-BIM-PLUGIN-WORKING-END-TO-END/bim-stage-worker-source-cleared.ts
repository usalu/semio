import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex"),parent=await readFile(join(gen,"bim-atomic-guest-release-stage/review.json"));if(sha(parent)!=="c1f6f881f3fbf6a437f4a35f2e10e6349bb974980839cf9ab8c7fe2337f0aa6a")throw Error("parent changed");const selected=await readFile(join(gen,"bim-page-open-custody-749ff7546b695653594a.json"));const readStage=async(stage:string,suffix:string)=>{const dir=join(gen,stage),r=JSON.parse(await readFile(join(dir,"review.json"),"utf8")),row=r.changes.find((x:any)=>x.path.endsWith(suffix));if(!row)throw Error("missing "+suffix);const s=await readFile(join(dir,row.after),"utf8");if(sha(s)!==row.after)throw Error("object");return {path:row.path,text:s}};function once(s:string,a:string,b:string){const i=s.indexOf(a);if(i<0||i!==s.lastIndexOf(a))throw Error("anchor "+a);return s.slice(0,i)+b+s.slice(i+a.length)}
const tsBase=await readStage("bim-atomic-guest-release-stage","atomic-applied-wire.ts"),rustBase=await readStage("bim-atomic-guest-release-stage","atomic-applied-wire.rs"),schemaBase=await readStage("bim-atomic-guest-release-stage","🧬️.json"),inboxBase=await readStage("bim-atomic-guest-release-stage","📥️atomic-inbox.rs"),receiveBase=await readStage("bim-atomic-guest-release-stage","📥️atomic-receive.rs"),corrBase=await readStage("bim-worker-source-confirmation-stage","source-atomic-correlation.ts"),brokerBase=await readStage("bim-worker-source-confirmation-stage","📦️atomic-hub-group/🟦️.ts"),backboneBase=await readStage("bim-worker-source-confirmation-stage","📬️document-backbone/🟦️.ts"),reserveBase=await readStage("bim-worker-source-confirmation-stage","🧷️actor-reservation/🟦️.ts"),coordBase=await readStage("bim-worker-source-confirmation-stage","source-confirmation.ts");
let ts=once(tsBase.text,'kind:"offer"|"receipt"|"released"|"release-ack"','kind:"offer"|"receipt"|"released"|"release-ack"|"cleared"');ts=once(ts,'v.kind!=="released"&&v.kind!=="release-ack"','v.kind!=="released"&&v.kind!=="release-ack"&&v.kind!=="cleared"');ts=once(ts,'v.kind==="released"?3:4','v.kind==="released"?3:v.kind==="release-ack"?4:5');ts=once(ts,'data[4]!==3&&data[4]!==4','data[4]!==3&&data[4]!==4&&data[4]!==5');ts=once(ts,'data[4]===3?"released":"release-ack"','data[4]===3?"released":data[4]===4?"release-ack":"cleared"');ts+=`/** 🧾 Compares cleared identity without asserting the sender or paid release. */
export function matchesAtomicClearedWireV1(offer:unknown,cleared:unknown):boolean{try{const a=checked(offer),b=checked(cleared);return a.kind==="offer"&&b.kind==="cleared"&&a.nonce===b.nonce&&a.generation===b.generation&&a.first===b.first&&a.last===b.last&&a.digest===b.digest}catch{return false}}
`;
let rust=once(rustBase.text,"pub enum Kind { Offer, Receipt, Released, ReleaseAck }","pub enum Kind { Offer, Receipt, Released, ReleaseAck, Cleared }");rust=once(rust,"Kind::Released => 3, Kind::ReleaseAck => 4","Kind::Released => 3, Kind::ReleaseAck => 4, Kind::Cleared => 5");rust=once(rust,"3 => Kind::Released, 4 => Kind::ReleaseAck, _ => return None","3 => Kind::Released, 4 => Kind::ReleaseAck, 5 => Kind::Cleared, _ => return None");rust=once(rust,"[Kind::Released, Kind::ReleaseAck]","[Kind::Released, Kind::ReleaseAck, Kind::Cleared]");
const schemaObj=JSON.parse(schemaBase.text);schemaObj.properties.kind.enum.push("cleared");const schema=JSON.stringify(schemaObj);
let inbox=once(inboxBase.text,"    pub last_released: Option<[u8; 77]>,","    pub last_released: Option<[u8; 77]>,\n    pub clear_announced: bool,");
let receive=receiveBase.text;
const ackStart=receive.indexOf("    if offer.kind == atomic_applied_wire::Kind::ReleaseAck {"),ackEnd=receive.indexOf("    if offer.kind != atomic_applied_wire::Kind::Offer",ackStart);if(ackStart<0||ackEnd<0)throw Error("ack anchors");let ack=receive.slice(ackStart,ackEnd);
ack=once(ack,`            if expected.as_slice() == payload { return Ok(()); }`,`            if expected.as_slice() == payload {
                if !binding.atomic.clear_announced { return Ok(()); }
                let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
                let grant = cx.retained_grant();
                if let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| {
                    if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
                    binding.atomic.clear_announced = false;
                    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
                })? {
                    cx.consume_work(performed);
                    cx.consume_retained(result.map_err(|error: semio_framework_value::ValueError| error.into_fault())?)?;
                }
                return Ok(());
            }`);
ack=once(ack,"            binding.atomic.last_released = Some(expected);\n            binding.atomic.released = None;","            binding.atomic.last_released = Some(expected);\n            binding.atomic.clear_announced = false;\n            binding.atomic.released = None;");
receive=receive.slice(0,ackStart)+ack+receive.slice(ackEnd);
receive=once(receive,"    if !binding.atomic.terminal() { return Err(plugin_internal_fault(\"atomic source binding busy\").into()); }","    if !binding.atomic.terminal() || (binding.atomic.last_released.is_some() && !binding.atomic.clear_announced) { return Err(plugin_internal_fault(\"atomic source binding busy\").into()); }");
receive=once(receive,"            if !inbound && !outbound && !receipt_pending && !released_pending { continue; }","            let cleared_pending = binding.atomic.last_released.is_some() && !binding.atomic.clear_announced;\n            if !inbound && !outbound && !receipt_pending && !released_pending && !cleared_pending { continue; }");
receive=once(receive,"            } else if receipt_pending || released_pending {","            } else if receipt_pending || released_pending || cleared_pending {");
const marker="            return Ok(Some((instance_id, outcome, receipt)));";
receive=once(receive,marker,`            if receipt.is_none() && binding.atomic.last_released.is_some() && !binding.atomic.clear_announced {
                let uri = binding.uri.as_ref().ok_or_else(|| plugin_internal_fault("atomic source uri disappeared"))?;
                let bytes = 77usize.checked_add(uri.len()).and_then(|n| n.checked_add(size_of::<Effect>())).ok_or_else(|| plugin_internal_fault("atomic source clear extent"))?;
                let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: bytes, depth: 2, ..Default::default() };
                let grant = cx.retained_grant();
                if let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| {
                    if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok((None, RetainedCloneProgress::default())); }
                    let mut payload = binding.atomic.last_released.expect("atomic release checked"); payload[4] = 5;
                    let outgoing = Effect::SendMessage { target: MessageEndpoint::Backbone { uri: uri.clone() }, payload: payload.to_vec() };
                    binding.atomic.clear_announced = true;
                    Ok((Some(outgoing), RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes, ..Default::default() }))
                })? {
                    cx.consume_work(performed);
                    let (outgoing, retained) = result.map_err(|error: semio_framework_value::ValueError| error.into_fault())?;
                    cx.consume_retained(retained)?;
                    receipt = outgoing;
                }
            }
`+marker);
let corr=once(corrBase.text,"#owner:Owner|null=null;#groups:Group[]=[];#ids=new Set<string>();#parts=0;#bytes=0;","#owner:Owner|null=null;#groups:Group[]=[];#ids=new Set<string>();#parts=0;#bytes=0;#frontier=0;");
corr=once(corr," frontier():number{return 0}"," settle(owner:Owner,group:Group):boolean {try{if(owner!==this.#owner||!owner.current()||this.#groups[0]!==group||group.first!==this.#frontier+1)return false;if(!owner.current())return false;this.#frontier=group.last;this.#groups.shift();return true}catch{return false}}\n frontier():number{return this.#frontier}");
corr+=`/** ✅ Settles only the original current-owner record after a separately verified guest terminal. */
export function confirmAtomicSourceGroupV1(state:object,owner:Owner,group:Group):boolean{return owners.get(state)?.settle(owner,group)??false}
`;
const coordinator=`import { decodeAtomicAppliedWireV1, encodeAtomicAppliedWireV1, matchesAtomicAppliedWireV1, matchesAtomicReleasedWireV1, matchesAtomicClearedWireV1 } from "../../🧾️document-state/atomic-applied-wire.ts";
export type WorkerSourceOwnerV1=Readonly<{streamId:string;generation:number;current():boolean}>;
export type WorkerSourceGroupV1=Readonly<{streamId:string;generation:number;first:number;last:number;digest:string}>;
type Slot={owner:WorkerSourceOwnerV1;offer:Uint8Array;parts:readonly Uint8Array[];current:()=>boolean;confirm:(wire:Uint8Array)=>Promise<boolean>;settle:()=>boolean;applied:boolean;released:boolean;cleared:boolean;confirming:boolean;confirmAttempts:number;acking:boolean;attempts:number;barrierAttempts:number;done:Promise<void>;resolve:()=>void};
const alive=(slot:Slot)=>{try{return slot.owner.current()&&slot.current()}catch{return false}};
/** 🧷 Holds exact source custody until a guest clear witness and serialized turn barrier settle it. */
export class SourceConfirmationV1 {
 #slot:Slot|null=null;#last:Uint8Array|null=null;#sealed=false;
 open(owner:WorkerSourceOwnerV1,group:WorkerSourceGroupV1,parts:readonly Uint8Array[],current:()=>boolean,confirm:(wire:Uint8Array)=>Promise<boolean>,settle:()=>boolean):Readonly<{offer:Uint8Array;done:Promise<void>}> {
  if(this.#sealed||this.#slot||!owner.current()||!current()||owner.streamId!==group.streamId||owner.generation!==group.generation||parts.length!==group.last-group.first+1||parts.length<1||parts.length>32||parts.some(part=>!(part instanceof Uint8Array)||part.byteLength===0||part.byteLength>65578)||parts.reduce((sum,part)=>sum+part.byteLength,0)>2098496)throw Error("source-confirmation.admission");
  const nonce=crypto.randomUUID().replaceAll("-",""),offer=encodeAtomicAppliedWireV1({kind:"offer",nonce,generation:group.generation,first:group.first,last:group.last,digest:group.digest});let resolve!:()=>void;const done=new Promise<void>(r=>{resolve=r});
  const slot:Slot={owner,offer,parts:parts.slice(),current,confirm,settle,applied:false,released:false,cleared:false,confirming:false,confirmAttempts:0,acking:false,attempts:0,barrierAttempts:0,done,resolve};if(!alive(slot))throw Error("source-confirmation.owner");this.#slot=slot;return {offer:offer.slice(),done};
 }
 observe(payload:Uint8Array):boolean {
  if(!(payload instanceof Uint8Array)||payload.length<4||payload[0]!==83||payload[1]!==65||payload[2]!==80||payload[3]!==49)return false;
  const value=decodeAtomicAppliedWireV1(payload),slot=this.#slot;
  if(this.#last){const previous=decodeAtomicAppliedWireV1(this.#last);if(matchesAtomicReleasedWireV1(previous,value)||matchesAtomicClearedWireV1(previous,value))return true}
  if(!slot||!alive(slot))throw Error("source-confirmation.stale");const offer=decodeAtomicAppliedWireV1(slot.offer);
  if(matchesAtomicAppliedWireV1(offer,value)) { slot.applied=true;this.#confirm(slot);return true }
  if(matchesAtomicReleasedWireV1(offer,value)) {if(!slot.applied)throw Error("source-confirmation.premature");slot.released=true;this.#ack(slot);return true}
  if(matchesAtomicClearedWireV1(offer,value)) {if(!slot.released||slot.attempts===0)throw Error("source-confirmation.premature");slot.cleared=true;if(!slot.acking)this.#ack(slot);return true}
  throw Error("source-confirmation.foreign");
 }
 #confirm(slot:Slot):void {
  if(this.#slot!==slot||slot.confirming||slot.released||slot.confirmAttempts>=3||!alive(slot))return;
  slot.confirming=true;slot.confirmAttempts++;const confirmation=slot.offer.slice();confirmation[4]=2;
  void Promise.resolve().then(()=>{if(this.#slot!==slot||!alive(slot))throw Error("source-confirmation.stale");return slot.confirm(confirmation)}).then(()=>{slot.confirming=false;if(this.#slot===slot&&alive(slot)&&!slot.released&&slot.confirmAttempts<3)this.#confirm(slot)},()=>{slot.confirming=false;if(this.#slot===slot&&alive(slot)&&!slot.released&&slot.confirmAttempts<3)this.#confirm(slot)});
 }
 #ack(slot:Slot):void {
  if(this.#slot!==slot||slot.acking||!alive(slot)||(!slot.cleared&&slot.attempts>=3)||(slot.cleared&&slot.barrierAttempts>=3))return;
  slot.acking=true;if(!slot.cleared)slot.attempts++;else slot.barrierAttempts++;const ack=slot.offer.slice();ack[4]=4;
  void Promise.resolve().then(()=>{if(this.#slot!==slot||!alive(slot))throw Error("source-confirmation.stale");return slot.confirm(ack)}).then(ok=>{
   slot.acking=false;if(this.#slot!==slot||!alive(slot))return;
   if(ok&&slot.cleared){let settled=false;try{settled=slot.settle()}catch{return}if(!settled)return;this.#last=slot.offer.slice();this.#slot=null;slot.resolve();return}
   if((!slot.cleared&&slot.attempts<3)||(slot.cleared&&slot.barrierAttempts<3))this.#ack(slot);
  },()=>{slot.acking=false;if(this.#slot===slot&&alive(slot)&&((!slot.cleared&&slot.attempts<3)||(slot.cleared&&slot.barrierAttempts<3)))this.#ack(slot)});
 }
 seal():Promise<void>|null {if(!this.#slot)return null;this.#sealed=true;return this.#slot.done}
 state():"empty"|"waiting-confirmation"|"awaiting-release" {return !this.#slot?"empty":this.#slot.released?"awaiting-release":"waiting-confirmation"}
}
`;
let broker=once(brokerBase.text,"import { recordAtomicSourceGroupV1 }","import { recordAtomicSourceGroupV1, confirmAtomicSourceGroupV1 }");
broker=once(broker,"group: { streamId: string; generation: number; first: number; last: number; digest: string } } | null","record: NonNullable<ReturnType<typeof recordAtomicSourceGroupV1>>; group: { streamId: string; generation: number; first: number; last: number; digest: string } } | null");
broker=once(broker,"tracked = { source, group: { ...group, digest:","tracked = { source, record: group, group: { ...group, digest:");
broker=once(broker,"      await reservation.receiveAtomicSourceGroupV1(tracked.source, tracked.group, sealed.parts);","      const captured = tracked;\n      await reservation.receiveAtomicSourceGroupV1(captured.source, captured.group, sealed.parts, () => confirmAtomicSourceGroupV1(state, captured.source, captured.record));");
let backbone=once(backboneBase.text,"group: WorkerSourceGroupV1, parts: readonly Uint8Array[]): Promise<void> {","group: WorkerSourceGroupV1, parts: readonly Uint8Array[], settle: () => boolean): Promise<void> {");
backbone=once(backbone,"this.sourceConfirmation.open(source, group, parts, current, bytes => binding.port.receive(this.currentDocumentSource(), bytes))","this.sourceConfirmation.open(source, group, parts, current, bytes => binding.port.receive(this.currentDocumentSource(), bytes), settle)");
let reserve=once(reserveBase.text,"group: WorkerSourceGroupV1, parts: readonly Uint8Array[]): Promise<void> { return this.hub.backbone.receiveAtomicSourceGroupV1(source, group, parts); }","group: WorkerSourceGroupV1, parts: readonly Uint8Array[], settle: () => boolean): Promise<void> { return this.hub.backbone.receiveAtomicSourceGroupV1(source, group, parts, settle); }");
const files=[[tsBase,ts,"host"],[rustBase,rust,"guest"],[schemaBase,schema,"host"],[inboxBase,inbox,"guest"],[receiveBase,receive,"guest"],[corrBase,corr,"host"],[brokerBase,broker,"host"],[backboneBase,backbone,"host"],[reserveBase,reserve,"host"],[coordBase,coordinator,"host"]] as const,out=join(gen,"bim-worker-source-cleared-stage");await mkdir(out,{recursive:true});const changes=[];for(const [row,text,stage] of files){if(row.path.endsWith(".ts"))new Bun.Transpiler({loader:"ts"}).transformSync(text);const after=sha(text);await writeFile(join(out,after),text);changes.push({path:row.path,before:sha(row.text),after,source:"object",stage})}const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(parent),validatedSelectedSha256:sha(selected),changes});await writeFile(join(out,"review.json"),manifest);console.log(sha(manifest));
