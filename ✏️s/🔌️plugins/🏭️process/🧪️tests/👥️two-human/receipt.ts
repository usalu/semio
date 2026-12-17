import {isDeepStrictEqual as equal} from "node:util";
import contract from "./receipt-contract.json" with {type:"json"};

/** 🧭 Binds one Process browser report to its requested journey, locale and local endpoints. */
export type ProcessReceiptContextV1=Readonly<{hub:string;serve:string;tag:string;journey:"edit"|"cross-undo"|"concurrent"|"reconnect";locale:"en"|"de"}>;
const ensure=(value:unknown):void=>{if(!value)throw Error("Process receipt refused");};
const int=(value:unknown):value is number=>Number.isSafeInteger(value);
const ids=(steps:any[],strict=false):string[]=>{ensure(Array.isArray(steps));const found=steps.map((step,index)=>{ensure(step&&step.kind==="Cut"&&step.index===index&&typeof step.id==="string"&&step.id.length>0&&(!strict||/^step-[a-z0-9-]+$/u.test(step.id)));return step.id as string;});ensure(new Set(found).size===found.length);return found;};
const pair=(value:unknown):[number,number]=>{ensure(Array.isArray(value)&&value.length===2&&value.every(int));return value as [number,number];};
const sameSet=(actual:readonly string[],expected:readonly string[])=>actual.length===expected.length&&actual.every(value=>expected.includes(value));
const containsEdge=(tree:any[],id:string,parent:string)=>tree.some(edge=>edge.id===id&&edge.parent===parent);
function projection(steps:any[],binding:any,space:string,document:string,strict=false):string[]{
 for(const side of ["a","b"]){const mounted=binding[side].filter((row:any)=>row.visible===true&&row.space===space&&row.document===document);ensure(mounted.length>0&&mounted.every((row:any)=>row.role==="editor"&&row.instance&&row.window));}
 return ids(steps,strict);
}
function edit(checks:any,space:string,document:string):void{
 const a=checks["A edits → B sees"].detail,b=checks["B edits → A sees"].detail,undo=checks["A undoes own (B's stays)"].detail,reload=checks["reload converges"].detail;
 const [start,edited]=pair(a.hubHead),[before,after]=pair(undo.hubHead),reopened=reload.hubHead;
 ensure(int(reopened)&&0<=start&&start<edited&&edited<=before&&before<after&&after<reopened);
 ensure(a.verb==="addStep"&&a.a&&a.a===a.b&&b.a&&b.a===b.b&&b.a!==a.a&&Array.isArray(reload.settled)&&reload.settled.length===2&&reload.settled[0]&&reload.settled[0]===reload.settled[1]&&equal(reload.settled,reload.afterReload));
 const stages=checks["Process Add Step state converges"].detail.stages,names=["initial","after-a","after-b","after-a-undo","after-b-undo","after-b-redo","reload"];
 ensure(Array.isArray(stages)&&equal(stages.map((row:any)=>row.stage),names));const readings=stages.map((row:any)=>{ensure(row.spaceId===space&&row.documentId===document&&equal(row.a,row.b));return projection(row.a,row.binding,space,document);});
 const [initial,first,both,aUndo,bUndo,bRedo,reloaded]=readings;ensure(initial.length===1&&first.length===2&&both.length===3&&first.includes(initial[0])&&first.every((id:string)=>both.includes(id)));
 const aIds=first.filter((id:string)=>id!==initial[0]),bIds=both.filter((id:string)=>!first.includes(id));ensure(aIds.length===1&&bIds.length===1);
 ensure(sameSet(aUndo,[initial[0],bIds[0]])&&equal(bUndo,initial)&&sameSet(bRedo,[initial[0],bIds[0]])&&equal(reloaded,bRedo));
}
function reconnect(checks:any,space:string,document:string):void{
 const names=["A responsive during outage","B edits while A disconnected","same artifact catches up","A edits after reconnect"],details=names.map(name=>checks[name].detail);ensure(details.every(detail=>detail.artifactId===document));
 const [,offline,,next]=details,[start,committed]=pair(offline.hubHead),[resumed,continued]=pair(next.hubHead);ensure(offline.verb==="addStep"&&next.verb==="addStep"&&0<=start&&start<committed&&committed<=resumed&&resumed<continued);
 const stages=checks["Process Add Step reconnects"].detail.stages;ensure(Array.isArray(stages)&&equal(stages.map((row:any)=>row.stage),["initial","offline","caught-up","after-reconnect"]));
 for(const stage of stages){ensure(stage.spaceId===space&&stage.documentId===document);for(const side of ["a","b"])projection(stage[side],stage.binding,space,document,true);}
 const [base,lost,caught,after]=stages,peer=lost.b,both=after.a;ensure(base.a.length===0&&base.b.length===0&&lost.a.length===0&&peer.length===1&&equal(caught.a,peer)&&equal(caught.b,peer)&&equal(after.b,both)&&both.length===2);ensure(new Set(both.map((row:any)=>row.id)).size===2&&both.some((row:any)=>row.id===peer[0].id));
}
function concurrent(checks:any,document:string,locale:string):void{
 const start=checks["Both share a split baseline"].detail,both=checks["Both author at once"].detail,done=checks["Concurrent edits converge"].detail,commit=checks["Hub commits both edits"].detail;
 ensure(start.artifactId===document&&start.locale===locale);const before=ids(start.before,true);ensure(before.length===1&&equal(start.pieces,[before[0]+"#0",before[0]+"#1"])&&equal(start.treeA,start.treeB));const pieces=start.pieces,tree=start.treeA;
 ensure(new Set(tree.map((edge:any)=>edge.id)).size===tree.length&&tree.filter((edge:any)=>edge.parent===null).length===1&&tree.filter((edge:any)=>edge.id===before[0]&&edge.parent!==null).length===1&&pieces.every((piece:string)=>containsEdge(tree,piece,before[0])));
 ensure(both.artifactId===document&&both.verb==="addStep"&&both.windowMs===contract.concurrentWindowMs&&equal(both.pieces,pieces)&&int(both.submittedGapMs)&&both.submittedGapMs>=0&&both.submittedGapMs<=both.windowMs);
 ensure(done.artifactId===document&&done.locale===locale&&equal(done.before,start.before)&&equal(done.pieces,pieces));const aa=ids(done.a,true),bb=ids(done.b,true),added=aa.filter(id=>!before.includes(id));ensure(equal(aa,bb)&&aa.length===before.length+2&&before.every(id=>aa.includes(id))&&added.length===2);
 for(const key of ["treeA","treeB"]){const parents=done[key].filter((edge:any)=>added.includes(edge.id)).map((edge:any)=>edge.parent).sort();ensure(equal(parents,pieces));}
 const [head0,head1]=pair(commit.hubHead);ensure(commit.artifactId===document&&head0>=0&&head1>=head0+2);
}
function crossUndo(checks:any,document:string):void{
 const get=(name:string)=>checks[name].detail,first=get("A edits → B sees"),second=get("B edits → A sees"),{seed,aId:a,bId:b}=second;ensure(new Set([seed,a,b]).size===3&&first.seed===seed&&first.aId===a&&first.verb==="addStep");
 const pieces=[seed+"#0",seed+"#1"];ensure(equal(first.pieces,pieces)&&equal(second.pieces,pieces));
 const stages=[[first,[seed,a]],[second,[seed,a,b]],[get("B's undo withdraws only B's edit"),[seed,a]],[get("B's next undo leaves A's edit alone"),[seed,a]],[get("B's redo restores only B's edit"),[seed,a,b]],[get("A's undo under B's later edit keeps B's edit"),[seed,b]],[get("A's redo restores A's edit under B's"),[seed,a,b]],[get("the hub refuses another actor's crafted undo of A's edit, and nothing changes"),[seed,a,b]]] as const;
 let previous:number|undefined;for(const [index,[detail,expected]] of stages.entries()){
  ensure(detail.artifactId===document&&detail.seed===seed&&detail.aId===a&&(index===0||detail.bId===b)&&equal(detail.a,detail.b)&&sameSet(ids(detail.a,true),expected));
  for(const tree of [detail.treeA,detail.treeB]){ensure(new Set(tree.map((edge:any)=>edge.id)).size===tree.length&&tree.some((edge:any)=>edge.id===seed&&edge.parent!==null)&&pieces.every(piece=>containsEdge(tree,piece,seed)));for(const id of [a,b])if(expected.includes(id))ensure(containsEdge(tree,id,pieces[id===a?0:1]));}
  const [before,after]=pair(detail.hubHead);ensure(before>=0&&after>=0&&([0,1,2,4,5,6].includes(index)?after>before:after>=before)&&(previous===undefined||before===previous));previous=after;
 }
 const forged=stages[7][0],prior=stages[6][0];ensure(forged.hubHead[0]===forged.hubHead[1]&&forged.hubAccepted===false&&forged.persisted===false&&typeof forged.refusal==="string"&&forged.refusal.includes("history.foreign-transition")&&Array.isArray(forged.aOperations)&&forged.aOperations.length>0&&forged.aOperations.every((value:any)=>typeof value==="string"&&value.length>0)&&["a","b","treeA","treeB"].every(key=>equal(forged[key],prior[key])));
}
/** ✅ Applies the complete Process two-peer receipt law; malformed or mismatched reports are refused. */
export function verifyProcessReceiptV1(report:unknown,context:ProcessReceiptContextV1):boolean{
 try{
  const r=report as any,definition=contract.journeys.find(row=>row.id===context.journey),language=contract.locales.find(row=>row.id===context.locale);ensure(definition&&language&&r.tag===context.tag&&r.hub===context.hub&&equal(r.serves,[context.serve,context.serve])&&r.journey===context.journey&&r.locale===language!.browser&&equal(r.kinds,[contract.kind])&&r.spaceId&&!r.fatal&&!r.cancelled&&Array.isArray(r.rows)&&r.rows.length===1);
  const row=r.rows[0],checks=row.checks;ensure(row.kindId===contract.kind&&row.plugin==="process"&&row.artifactId&&row.pass===true&&equal(row.faults,{A:[],B:[]})&&definition!.required.every(name=>Object.hasOwn(checks,name))&&Object.values(checks).every((check:any)=>check.pass===true));
  if(context.journey==="edit")edit(checks,r.spaceId,row.artifactId);else if(context.journey==="reconnect")reconnect(checks,r.spaceId,row.artifactId);else if(context.journey==="concurrent")concurrent(checks,row.artifactId,context.locale);else crossUndo(checks,row.artifactId);
  return true;
 }catch{return false;}
}
