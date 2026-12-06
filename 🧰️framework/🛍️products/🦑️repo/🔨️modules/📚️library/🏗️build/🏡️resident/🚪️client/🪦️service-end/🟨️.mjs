import{renderBothV1}from"../../📨️protocol/🎚️policy/🟨️.mjs";

/** 🪦️ Names why the service a plan request was connected to ended, for the progress text and the follow decision: `replaced` (the service handed over, or the settled implementation of the tree is another one than the service runs), `warden` (the host warden cancelled it: its cancel record, in both languages, is the detail), else `lost` (a crash or an outside kill: the exit record is the detail). A tree whose service files are still being edited is not a replacement: only the settled implementation counts.
 * @see ../🛰️plan/🟨️.mjs `requestPlanV1`, ../../🧪️tests/🪦️service-end/🟦️.ts */
export function serviceEndCauseV1({reason,connected,settled,warden,exit}){
 if(reason==="handover")return Object.freeze({kind:"replaced"});
 if(warden!==undefined)return Object.freeze({kind:"warden",detail:warden});
 if(typeof settled==="string"&&settled!==connected)return Object.freeze({kind:"replaced",next:settled});
 return Object.freeze({kind:"lost",detail:{en:String(exit??"no exit record"),de:String(exit??"no exit record")}});
}

/** 🪦️ The bilingual line of an ended service for the progress of the request. */
export function serviceEndMessageV1(cause,{count,limit}){
 const fields={count,limit,next:String(cause.next??"").slice(0,12)};
 if(cause.kind==="replaced")return renderBothV1(cause.next===undefined?"host-service-handover-follow":"host-service-ended-replaced",fields);
 const detail={en:cause.detail.en,de:cause.detail.de},made=renderBothV1("host-service-ended-"+cause.kind,{...fields,detail:"\u0000"});
 return Object.fromEntries(Object.entries(made).map(([language,text])=>[language,text.replace("\u0000",detail[language]??detail.en)]));
}

/** 🛡️ The warden cancel record of the service process as text in both languages, `undefined` when the warden did not cancel it (or no warden is installed).
 * @see ../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts `readHostWardenCancelV1` */
export async function wardenCauseOfServiceV1(pid){
 if(!Number.isSafeInteger(pid)||pid<=0)return undefined;
 try{
  const loop=await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),warden=await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts"),record=loop.readHostWardenCancelV1(pid);
  return record===null?undefined:{en:warden.formatHostWardenCancelLineV1("en",record),de:warden.formatHostWardenCancelLineV1("de",record)};
 }catch{return undefined;}
}
