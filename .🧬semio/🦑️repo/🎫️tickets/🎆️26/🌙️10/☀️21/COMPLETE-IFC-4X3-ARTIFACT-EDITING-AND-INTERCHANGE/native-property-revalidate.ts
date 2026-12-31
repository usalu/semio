/** 🧭 Ticket-only draft controller; its snapshot and write authority must come from the session owner. */
type Target=Readonly<{product:string;relation:string;set:string;property:string}>;
export type PropertyProofV1=Target & Readonly<{raw:string;type:string;unitHash:string;ownershipHash:string;revision:string;eligible:true}>;
export interface PropertyRevalidationOwnerV1 {
  revalidate(target:Target,signal:AbortSignal):Promise<PropertyProofV1>;
  write(revision:string,target:Target,draft:string,signal:AbortSignal):Promise<void>;
}
type Options=Readonly<{input:HTMLTextAreaElement;apply:HTMLButtonElement;actions:HTMLElement;status:HTMLElement;language:"en"|"de";port:PropertyRevalidationOwnerV1;isCurrent:()=>boolean;onDiscard:()=>void;onApplied:()=>void}>;
const labels={
 en:{recheck:"Recheck draft",discard:"Discard draft",cancel:"Cancel recheck",stale:"Model changed. Your draft is retained and cannot be applied yet.",checking:"Checking the current property",changed:"Property or ownership changed. Your draft is retained; writing is refused.",ready:"Property rechecked. You can apply your draft.",writing:"Applying draft",failed:"The operation failed. Your draft is retained.",applied:"Draft applied."},
 de:{recheck:"Entwurf erneut prüfen",discard:"Entwurf verwerfen",cancel:"Prüfung abbrechen",stale:"Das Modell wurde geändert. Ihr Entwurf bleibt erhalten und kann noch nicht angewendet werden.",checking:"Aktuelle Eigenschaft wird geprüft",changed:"Eigenschaft oder Zuständigkeit geändert. Ihr Entwurf bleibt erhalten; Schreiben wird verweigert.",ready:"Eigenschaft erneut geprüft. Sie können Ihren Entwurf anwenden.",writing:"Entwurf wird angewendet",failed:"Der Vorgang ist fehlgeschlagen. Ihr Entwurf bleibt erhalten.",applied:"Entwurf angewendet."}
} as const;
const keys=["product","relation","set","property","raw","type","unitHash","ownershipHash","revision","eligible"];
const text=(v:unknown,max:number)=>typeof v==="string"&&v.length>0&&new TextEncoder().encode(v).length<=max;
const id=(v:unknown)=>typeof v==="string"&&/^[1-9][0-9]{0,19}$/.test(v)&&BigInt(v)<=18446744073709551615n;
const hash=(v:unknown)=>typeof v==="string"&&/^[0-9a-f]{64}$/.test(v);
function valid(v:unknown):v is PropertyProofV1 {
 if(!v||typeof v!=="object"||Array.isArray(v)||Object.getPrototypeOf(v)!==Object.prototype||Object.keys(v).sort().join()!==[...keys].sort().join())return false;
 const x=v as Record<string,unknown>;
 return ["product","relation","set","property"].every(k=>id(x[k]))&&text(x.raw,8192)&&text(x.type,128)&&text(x.revision,256)&&hash(x.unitHash)&&hash(x.ownershipHash)&&x.eligible===true;
}
const same=(a:PropertyProofV1,b:PropertyProofV1)=>keys.filter(k=>k!=="revision").every(k=>a[k as keyof PropertyProofV1]===b[k as keyof PropertyProofV1]);
const target=(v:PropertyProofV1):Target=>({product:v.product,relation:v.relation,set:v.set,property:v.property});

/** 🔒 Rechecks the original property snapshot and retains stale text until explicit discard. */
export function createDraftRevalidationV1(options:Options,original:PropertyProofV1,draft:string) {
 if(!valid(original)||typeof draft!=="string")throw Error("property.baseline");
 const baseline=structuredClone(original),{input,apply,actions,status}=options,doc=input.ownerDocument,l=labels[options.language];
 const recheck=doc.createElement("button"),discard=doc.createElement("button"),cancel=doc.createElement("button");
 recheck.type=discard.type=cancel.type="button";recheck.dataset.action="revalidate";discard.dataset.action="discard";cancel.dataset.action="cancel";
 recheck.textContent=l.recheck;discard.textContent=l.discard;cancel.textContent=l.cancel;actions.append(recheck,discard,cancel);status.setAttribute("role","status");status.setAttribute("aria-live","polite");input.value=draft;
 let phase:"stale"|"checking"|"ready"|"applying"|"changed"|"failed"|"applied"="stale",active:AbortController|undefined,serial=0,revision:string|undefined,port=options.port,disposed=false;
 const live=()=>{try{return !disposed&&options.isCurrent()}catch{return false}};
 const stop=()=>{serial++;active?.abort();active=undefined;revision=undefined};
 const render=()=>{
  const busy=phase==="checking"||phase==="applying",ready=phase==="ready"&&live()&&!!revision;
  input.readOnly=!ready;apply.disabled=!ready;recheck.disabled=busy||!live();discard.disabled=busy;cancel.hidden=!busy;
  status.textContent=phase==="stale"?l.stale:phase==="checking"?l.checking:phase==="changed"?l.changed:phase==="ready"?l.ready:phase==="applying"?l.writing:phase==="applied"?l.applied:l.failed;
 };
 const markStale=()=>{if(disposed)return;stop();phase="stale";render()};
 const runCheck=()=>{
  if(!live()||phase==="checking"||phase==="applying")return;
  stop();const controller=new AbortController(),token=++serial;active=controller;phase="checking";render();
  const current=()=>live()&&serial===token&&!controller.signal.aborted;
  void Promise.resolve().then(()=>{if(!current())throw Error("property.retired");return port.revalidate(target(baseline),controller.signal)}).then(value=>{
   if(!current()){if(!disposed&&serial===token){phase="stale";render()}return}
   active=undefined;if(!valid(value)||!same(baseline,value)){phase="changed";render();return}
   revision=value.revision;phase="ready";render();
  },()=>{if(current()){active=undefined;phase="failed";render()}else if(!disposed&&serial===token){phase="stale";render()}});
 };
 const runWrite=()=>{
  if(!live()||phase!=="ready"||!revision)return;
  const expected=revision,value=input.value;stop();const controller=new AbortController(),token=++serial;active=controller;phase="applying";render();
  const current=()=>live()&&serial===token&&!controller.signal.aborted;
  void Promise.resolve().then(()=>{if(!current())throw Error("property.retired");return port.write(expected,target(baseline),value,controller.signal)}).then(()=>{
   if(!current()){if(!disposed&&serial===token){phase="stale";render()}return}
   active=undefined;phase="applied";render();options.onApplied();
  },()=>{if(current()){active=undefined;phase="failed";render()}else if(!disposed&&serial===token){phase="stale";render()}});
 };
 const cancelWork=()=>{if(phase==="checking"||phase==="applying")markStale()};
 const discardDraft=()=>{if(!disposed&&phase!=="checking"&&phase!=="applying"){stop();phase="stale";render();options.onDiscard()}};
 recheck.addEventListener("click",runCheck);discard.addEventListener("click",discardDraft);cancel.addEventListener("click",cancelWork);apply.addEventListener("click",runWrite);render();
 return {markStale,setPort(next:PropertyRevalidationOwnerV1){markStale();port=next},dispose(){if(disposed)return;stop();disposed=true;input.readOnly=true;apply.disabled=true;recheck.remove();discard.remove();cancel.remove();apply.removeEventListener("click",runWrite)}};
}
