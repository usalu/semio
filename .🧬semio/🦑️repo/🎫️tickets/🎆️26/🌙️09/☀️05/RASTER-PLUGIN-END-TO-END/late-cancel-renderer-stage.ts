import {plugin} from "bun";
import {Database} from "bun:sqlite";
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
const target=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts");
let source=await readFile(target,"utf8");
const sha=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
assert.equal(sha(source),"50ed82f29b3389ecc10649cdab46605965b2f66f7beaeafa43e5d490cc0755de");
const from='import { startedTypedOperationV1, typedOperationCancellationActionV1 }';
const to='import { startedTypedOperationV1, typedOperationCancellationActionV1, operationDocumentCancellationTargetV1, OPERATION_ALREADY_FINISHED_CODE_V1 }';
const anchor='      if (!ownsEffects) return programInputResultV1(applied(), settledProgramOutputV1(response.output, startedOperation !== undefined, completion));';
const insertion=`      if (response.output === false && operationDocumentCancellationTargetV1(action, targetSession.instanceId) !== undefined) {
        if (!isCurrentEffectOwner(actionOwner)) return programInputResultV1(refuse("owner-mismatch", "typed operation owner is no longer current"), settledProgramOutputV1(response.output, startedOperation !== undefined, completion));
        const code = OPERATION_ALREADY_FINISHED_CODE_V1;
        const notice = appFaultNoticeV1({ code, severity: "info" }, targetSession.app, uiTerminologyRef.current);
        if (notice !== null) core.showTransientNotice(notice.text, notice.kind, notice.code);
        return programInputResultV1(refuse("not-applied", code, notice !== null), settledProgramOutputV1(response.output, startedOperation !== undefined, completion));
      }
`;
assert.equal(source.split(from).length,2);assert.equal(source.split(anchor).length,2);
if(process.argv.includes("--candidate"))source=source.replace(from,to).replace(anchor,insertion+anchor);
console.log("candidate source sha256",sha(source));
await plugin({name:"late-cancel-renderer",setup(b){b.onLoad({filter:/program-dispatch\/🟦️[.]ts$/},async a=>({contents:source,loader:"ts",resolveDir:dirname(a.path)}));}});
const {syncShellLabelLocale}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx"));syncShellLabelLocale("en");
const {dispatchProgramAction}=await import(target);
const fixture=await Bun.file(new URL("./late-cancel-renderer.fixture.json",import.meta.url)).json();
const db=new Database(":memory:");
const query=db.query("select case when ? = 0 and ? = 'cancelTypedOperation' and length(?) = 16 and length(?) = 16 then case when ? then 'not-applied' else 'owner-mismatch' end else 'applied' end as result");
for(const c of fixture.cases){const expected=(query.get(c.output,c.action,c.args.operationId,c.args.generation,c.current) as any).result;assert.equal(expected,c.expect,c.id)}
db.close();
for(const c of fixture.cases){
 let current=true,effects=0;const action={controllerId:"controller",action:c.action,args:c.args};
 const session={pluginId:"test",instanceId:7,app:{id:"editor",modes:[],windowKinds:[],commands:[],faultNotices:[]},viewState:{}};
 const plugin={handleAction:async()=>({output:c.output,historyPatch:undefined,requestedEffects:[],uiScope:undefined}),subscribeOperationCompletions:()=>()=>{}};
 const outcome=await dispatchProgramAction({
 sessionWorkRef:{current:{begin:()=>()=>{}}},isCurrentEffectOwner:()=>current,applyHistoryPatch:()=>{},applyLeftoverInteractionView:()=>{},historyStore:{get:()=>({})},refreshHistorySnapshot:()=>{},
 applyHostEffects:async()=>{effects++;current=c.current},observeLocalInteraction:()=>{},awaitOperationSettle:async()=>null,uiTerminologyRef:{current:"native"},uiLocale:"en",
 dropForSealedInstance:()=>false,dropForRetiredInstance:()=>false,targetSession:session,plugin,dispatchViewState:{},action,dispatchExtraInstances:[],dispatchWindowId:undefined,
 entry:{provenance:{origin:"user",inputSeq:1}},actionOwner:{},lifecycle:undefined,onAction:async()=>({kind:"applied"}),actionOrigin:null,hostWindowId:undefined,
 core:{localSourceOwnerRef:{current:null},showTransientNotice:()=>{},isViewerReadOnlyFault:()=>false,isMutationRejectedFault:()=>false},applied:()=>({kind:"applied"}),refuse:(reason:string,detail?:string,notified?:boolean)=>({kind:"refused",reason,detail,notified}),refusalReasonForError:(e:any)=>{throw e},propagateFailure:true
 } as never);
 assert.equal(effects,1,c.id+" effects");assert.equal(outcome.kind==="applied"?"applied":outcome.reason,c.expect,c.id);if(c.expect==="not-applied")assert.equal(outcome.detail,"interactive-job.cancellation-already-finished");
}
console.log("actual program dispatch exact cancel false and owner tests passed");
