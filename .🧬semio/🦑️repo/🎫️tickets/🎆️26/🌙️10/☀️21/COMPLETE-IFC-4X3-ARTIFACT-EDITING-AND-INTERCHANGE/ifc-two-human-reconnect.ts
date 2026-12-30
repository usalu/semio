/** 🔌 Validates structured IFC two-editor reconnect evidence, not the underlying claims. */
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const helper=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🟦️.ts");
const {reconnectWitnessCompleteV1}=await import(pathToFileURL(helper).href);
const {ifcIsSubtype}=await import(pathToFileURL(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/🟦️.ts")).href);
const record=(v:unknown):v is Record<string,any>=>v!==null&&typeof v==="object"&&!Array.isArray(v);
const text=(v:unknown):v is string=>typeof v==="string"&&v.trim().length>0;
const head=(v:unknown):v is number=>typeof v==="number"&&Number.isSafeInteger(v)&&v>=0;
const guid=(v:unknown):v is string=>typeof v==="string"&&/^[0-3][0-9A-Za-z_$]{21}$/u.test(v);
const digest=(v:unknown):v is string=>typeof v==="string"&&/^[0-9a-f]{64}$/u.test(v);

/** 🧭 Checks scoped checkpoints, authoritative order, stale retention and convergence. */
export function ifcTwoHumanReconnectComplete(value:unknown):boolean{
 if(!record(value)||!text(value.spaceId)||!text(value.artifact)||!guid(value.globalId)||value.authenticated!==true||!head(value.outageMs)||value.outageMs<1||value.outageMs>30000||value.staleRejected!==true||!text(value.targetType)||!ifcIsSubtype(value.targetType,"IFCROOT")||!digest(value.baselineGeometryDigest))return false;
 const {spaceId,artifact,globalId,rows,events,exports:outputs,foreign}=value;
 if(!Array.isArray(rows)||rows.length!==5||!Array.isArray(events)||events.length!==2||!Array.isArray(outputs)||outputs.length!==2||!record(foreign))return false;
 const stages=["initial","offline","caught-up","stale","after-reconnect"];
 if(!rows.every((r,i)=>record(r)&&r.stage===stages[i]&&r.spaceId===spaceId&&r.documentId===artifact&&head(r.head)&&record(r.a)&&record(r.b)))return false;
 if(!reconnectWitnessCompleteV1(rows.filter((r:any)=>r.stage!=="stale"),spaceId,artifact))return false;
 const [initial,offline,caught,stale,final]=rows as any[];
 const a0=initial.a,b0=initial.b;
 if(![a0,b0].every(v=>text(v.actor)&&text(v.session)&&text(v.context))||a0.actor===b0.actor||a0.session===b0.session||a0.context===b0.context)return false;
 if(!rows.every((r:any)=>[r.a,r.b].every((v:any,i:number)=>{const expected=i===0?a0:b0;return text(v.actor)&&v.actor===expected.actor&&text(v.session)&&v.session===expected.session&&text(v.context)&&v.context===expected.context&&v.artifact===artifact&&v.globalId===globalId&&head(v.revision)&&typeof v.name==="string"&&(v.pending===null||typeof v.pending==="string")&&typeof v.responsive==="boolean";})))return false;
 const h0=initial.head,h1=offline.head,h2=final.head,old=a0.name,peer=offline.b.name,unsent=offline.a.pending,last=final.a.name;
 if(!head(value.staleBaseRevision)||value.staleBaseRevision!==h0||value.staleBaseRevision>=h1||value.staleHeadBefore!==h1||value.staleHeadAfter!==h1||value.staleSubmittedName!==unsent)return false;
 if(!(h1>h0&&h2>h1)||caught.head!==h1||stale.head!==h1||a0.revision!==h0||b0.revision!==h0||old!==b0.name||a0.pending!==null||b0.pending!==null)return false;
 if(!text(old)||!text(peer)||!text(unsent)||!text(last)||new Set([old,peer,unsent,last]).size!==4)return false;
 if(!offline.a.responsive||offline.a.revision!==h0||offline.a.name!==old||offline.b.revision!==h1||offline.b.pending!==null)return false;
 if(![caught,stale].every((r:any)=>r.a.revision===h1&&r.b.revision===h1&&r.a.name===peer&&r.b.name===peer&&r.a.pending===unsent&&r.b.pending===null))return false;
 if(final.a.revision!==h2||final.b.revision!==h2||final.b.name!==last||final.a.pending!==null||final.b.pending!==null)return false;
 if(!events.every(record)||events[0].head!==h1||events[0].actor!==b0.actor||events[0].name!==peer||events[1].head!==h2||events[1].actor!==a0.actor||events[1].name!==last||!events.every((e:any)=>e.artifact===artifact&&e.globalId===globalId))return false;
 if(!outputs.every(record)||!outputs.every((e:any,i:number)=>{const v=i===0?a0:b0;return e.actor===v.actor&&e.context===v.context&&e.artifact===artifact&&e.globalId===globalId&&e.type===value.targetType&&e.name===last&&e.geometryDigest===value.baselineGeometryDigest;}))return false;
 return text(foreign.artifact)&&foreign.artifact!==artifact&&foreign.globalId===globalId&&head(foreign.beforeHead)&&foreign.beforeHead===foreign.afterHead&&typeof foreign.beforeName==="string"&&foreign.beforeName===foreign.afterName;
}
