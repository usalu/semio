/** 🔬️ Exact candidate-only observation of the two per-file dispatch routes. */
import { createHash } from "node:crypto";
export const IMPORT_OVERLAY_ASSET = "chunk-3wdUSTVF.js";
export const IMPORT_OVERLAY_SHA256 = "ee2f9982bf898f28a6b4243cb159800616a7e5b022ab616bac1061cc64a7356e";
export const IMPORT_OVERLAY_CORE = "26036a7230d841e2175df0bc057294310b50e36c0fd3694d22190878dffc11c6";
const insert = 'async function dIn(t,e,n,r,i,o,s){';
const staged = 'await r(e,{...s,...lSe(f.name,h,n?{index:u,total:a}:void 0)})';
const natural = 'await i(r,{formatKind:e,extension:f,mediaType:t.mediaType,binary:!0},{id:e,args:n},u,{signal:h.signal,progress:h.progress,notice:p=>{const g=uce(p);g&&c(l(g))}})';
const stagedEnd = 'd+=1,o?.(d,c)}}const fF="importAbort"';
const naturalStart = 'async function OPn({spec:t,actionId:e,args:n,instanceId:r,send:i,files:o,track:s,notify:a,word:l,show:c,current:d}){for(const u of o){if(!d())return;';
const naturalEnd = 'if(h.signal.aborted)return}finally{h.finish()}}}async function jPn(';
const helper = 'function __semioImportEvent(info){try{console.log("semio.import-diagnostic "+JSON.stringify({...info,at:Date.now()}))}catch{}}async function __semioImportTrace(run,info){__semioImportEvent({...info,phase:"dispatch"});try{const result=await run();let outcome=null,status=null;try{const value=result?.outcome,state=result?.status;outcome=typeof value==="string"?value:typeof value?.kind==="string"?value.kind:null;status=typeof state==="string"?state:typeof state?.tag==="string"?state.tag:null}catch{}__semioImportEvent({...info,phase:"resolved",resultType:typeof result,outcome,status});return result}catch(error){__semioImportEvent({...info,phase:"rejected",error:String(error)});throw error}}';

export function instrumentImportBundle(bytes) {
  const sha = createHash("sha256").update(bytes).digest("hex");
  if (sha !== IMPORT_OVERLAY_SHA256) throw Error("import overlay bundle digest mismatch: " + sha);
  let text = bytes.toString("utf8");
  for (const anchor of [insert,staged,natural,stagedEnd,naturalStart,naturalEnd]) if (text.split(anchor).length !== 2) throw Error("import overlay anchor is not unique");
  text = text.replace(insert,helper + insert + '__semioImportEvent({branch:"staged",phase:"loop-start",total:t.length,action:e});try{');
  text = text.replace(stagedEnd,'d+=1,o?.(d,c)}}finally{__semioImportEvent({branch:"staged",phase:"loop-end",total:t.length,action:e})}}const fF="importAbort"');
  text = text.replace(naturalStart,'async function OPn({spec:t,actionId:e,args:n,instanceId:r,send:i,files:o,track:s,notify:a,word:l,show:c,current:d}){__semioImportEvent({branch:"natural",phase:"loop-start",total:o.length,action:e});try{for(const u of o){if(!d()){__semioImportEvent({branch:"natural",phase:"owner-invalid",name:u.name,index:o.indexOf(u),total:o.length,action:e});return;}');
  text = text.replace(naturalEnd,'if(h.signal.aborted)return}finally{h.finish()}}}finally{__semioImportEvent({branch:"natural",phase:"loop-end",total:o.length,action:e})}}async function jPn(');
  text = text.replace(staged,'await __semioImportTrace(()=>r(e,{...s,...lSe(f.name,h,n?{index:u,total:a}:void 0)}),{branch:"staged",name:f.name,index:u,total:a,action:e})');
  text = text.replace(natural,'await __semioImportTrace(()=>i(r,{formatKind:e,extension:f,mediaType:t.mediaType,binary:!0},{id:e,args:n},u,{signal:h.signal,progress:h.progress,notice:p=>{const g=uce(p);g&&c(l(g))}}),{branch:"natural",name:u.name,index:o.indexOf(u),total:o.length,bytes:u.size,action:e})');
  return text;
}
