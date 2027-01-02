import { openedEditorsScopeV1, type OpenedArtifactV1, type OpenedCheckV1, type OpenedUiV1 } from "../🟦️.ts";
import { parseCheckpointObservationV1 } from "./🟦️.ts";
const surfaceFields=["data-surface-role","data-surface-space-id","data-surface-document-id","data-surface-session-instance-id","data-surface-window-id"] as const;
const fields=["spaceId","documentId","checkpointId","descriptorDigestV1","head","aggregateSha256"] as const;
async function surfaces(ui:OpenedUiV1) {
 return (await ui.observe("[data-surface-role]",surfaceFields,false)).map(row=>({visible:row.visible,role:row.attributes[surfaceFields[0]]??"",space:row.attributes[surfaceFields[1]]??"",document:row.attributes[surfaceFields[2]]??"",instance:row.attributes[surfaceFields[3]]??"",window:row.attributes[surfaceFields[4]]??""}));
}
async function read(ui:OpenedUiV1,context:OpenedArtifactV1,signal:AbortSignal) {
 signal.throwIfAborted();
 await ui.click('[id="s-sync-status"]');
 signal.throwIfAborted();
 await ui.click("[data-semio-checkpoint-verify]");
 signal.throwIfAborted();
 const deadline=Date.now()+15000;
 for(;;){
  signal.throwIfAborted();
  const status=await ui.observe("[data-semio-shared-checkpoint]",["data-checkpoint-phase"],false);
  signal.throwIfAborted();
  if(status.length!==1||!status[0]!.visible)throw Error("checkpoint.panel");
  const phase=status[0]!.attributes["data-checkpoint-phase"];
  if(phase==="unavailable")throw Error("checkpoint.unavailable");
  if(phase==="verified")break;
  if(Date.now()>=deadline)throw Error("checkpoint.timeout");
  await new Promise<void>((resolve,reject)=>{const timer=setTimeout(()=>{signal.removeEventListener("abort",cancel);resolve();},100);const cancel=()=>{clearTimeout(timer);reject(signal.reason);};signal.addEventListener("abort",cancel,{once:true});});
 }
 const value:Record<string,unknown>={};
 for(const field of fields){signal.throwIfAborted();const rows=await ui.observe('[data-checkpoint-field="'+field+'"]',[],true);signal.throwIfAborted();if(rows.length!==1||!rows[0]!.visible)throw Error("checkpoint.field");if(field==="head"&&!/^(0|[1-9][0-9]*)$/u.test(rows[0]!.text))throw Error("checkpoint.head");value[field]=field==="head"?Number(rows[0]!.text):rows[0]!.text;}
 return parseCheckpointObservationV1(JSON.stringify(value),context);
}
/** 🔎️ Reads the user-facing verification of each already authenticated, mounted editor. */
export async function inspectOpenedSharedCheckpointV1(context:OpenedArtifactV1):Promise<readonly OpenedCheckV1[]> {
 context.signal.throwIfAborted();
 const before=await Promise.all([surfaces(context.a),surfaces(context.b)]);
 context.signal.throwIfAborted();
 if(!openedEditorsScopeV1(before[0],before[1],context.spaceId,context.documentId))throw Error("checkpoint.scope");
 const select=(rows:typeof before[0])=>rows.filter(row=>row.visible&&row.space===context.spaceId&&row.document===context.documentId).map(row=>[row.instance,row.window]).sort();
 const owners=before.map(select);
 if(owners[0]!.some(a=>owners[1]!.some(b=>a[0]===b[0])))throw Error("checkpoint.actors");
 const controller=new AbortController();
 const signal=AbortSignal.any([context.signal,controller.signal]);
 let a:ReturnType<typeof parseCheckpointObservationV1>,b:ReturnType<typeof parseCheckpointObservationV1>;
 try{[a,b]=await Promise.all([read(context.a,context,signal),read(context.b,context,signal)]);}finally{controller.abort();}
 context.signal.throwIfAborted();
 const after=await Promise.all([surfaces(context.a),surfaces(context.b)]);
 context.signal.throwIfAborted();
 if(!openedEditorsScopeV1(after[0],after[1],context.spaceId,context.documentId)||JSON.stringify(after.map(select))!==JSON.stringify(owners))throw Error("checkpoint.retired");
 if(fields.some(field=>a[field]!==b[field]))throw Error("checkpoint.diverged");
 return [{id:"shared-checkpoint",status:"passed",evidence:[JSON.stringify(a)]}];
}
