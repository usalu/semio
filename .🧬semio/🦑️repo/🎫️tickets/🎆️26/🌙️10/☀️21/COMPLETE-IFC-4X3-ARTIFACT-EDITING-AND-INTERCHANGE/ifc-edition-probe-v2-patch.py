from pathlib import Path
from difflib import unified_diff
import hashlib,json
T=Path(__file__).parent
pins=json.loads((T/'ifc-edition-probe-pins.json').read_text())
def rep(s,a,b):
 if s.count(a)!=1:raise ValueError(f'anchor expected once, got {s.count(a)}: {a}')
 return s.replace(a,b,1)
def edit(name,s):
 if name=='edition.ts':
  s=rep(s,'export function detectIfcEdition(source: string): IfcEdition {','export function detectIfcEdition(source: string, progress?: (work:number,budget:number)=>boolean): IfcEdition {')
  s=rep(s,'maxWork: 1_000_000 });','maxWork: 1_000_000, progress });')
  s=rep(s,'export type EditionRequest =\n','export type EditionRequest =\n  | { kind: "detect"; source: Blob }\n')
  s=rep(s,'export type EditionMessage =\n','export type EditionMessage =\n  | { kind: "detected"; edition: IfcEdition }\n  | { kind: "detect-error"; reason: IfcEditionDetectReason; detail: string }\n')
  s=rep(s,'{ kind: "error"; message: string };','{ kind: "error"; message: string; encoding?: boolean };')
  s+='\n'+(T/'ifc-edition-probe.ts').read_text()+'''
export type IfcEditionDetectReason = "malformed" | "work-limit" | "unsupported" | "encoding";
export class IfcEditionDetectError extends Error {
 constructor(readonly reason:IfcEditionDetectReason,detail:string){super(detail);this.name="IfcEditionDetectError";}
}
/** 🧵 Probe the source Blob in the existing disposable worker. */
export async function detectIfcEditionAsync(source:Blob,control:IfcIoControl):Promise<IfcEdition>{
 control.signal?.throwIfAborted();
 const url=new URL("./edition-worker.js",import.meta.url);
 if(typeof IFC_WORKER_VERSION==="string")url.searchParams.set("v",IFC_WORKER_VERSION);
 const worker=new Worker(url,{type:"module"});
 return new Promise((resolve,reject)=>{
  let done=false;
  const dispose=()=>{control.signal?.removeEventListener("abort",cancel);worker.onmessage=null;worker.onerror=null;worker.onmessageerror=null;worker.terminate();};
  const fail=(failure:unknown)=>{if(done)return;done=true;dispose();reject(failure);};
  const cancel=()=>fail(control.signal?.reason);
  control.signal?.addEventListener("abort",cancel,{once:true});
  worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{
   if(done)return;
   if(data.kind==="progress"){try{control.progress?.(data);}catch(failure){fail(failure);}return;}
   if(data.kind==="detect-error"){fail(new IfcEditionDetectError(data.reason,data.detail));return;}
   if(data.kind==="error"){fail(new Error(data.message));return;}
   if(data.kind!=="detected"){fail(new Error("Invalid IFC edition worker response"));return;}
   done=true;dispose();resolve(data.edition);
  };
  worker.onerror=event=>fail(new Error(event.message||"IFC edition worker failed"));
  worker.onmessageerror=()=>fail(new Error("IFC edition worker could not transfer the source"));
  try{control.signal?.throwIfAborted();worker.postMessage({kind:"detect",source} satisfies EditionRequest);}catch(failure){fail(failure);}
 });
}
'''
 if name=='edition-worker.ts':
  a='import type { EditionChange, EditionEdit, EditionEditState, EditionEntity, EditionMessage, EditionPreview, EditionRequest } from "./edition.ts";'
  s=rep(s,a,'import { detectIfcEdition, probeIfcEdition, IfcProbeEncodingError } from "./edition.ts";\n'+a)
  s=rep(s,'    if (data.kind === "open") return await open(data);','    if (data.kind === "detect") {\n      try {\n        let lastHeader = -Infinity;\n        const edition = await probeIfcEdition(data.source, text => detectIfcEdition(text, (work,budget) => {\n          const now=performance.now(); if(now-lastHeader>=75){lastHeader=now;worker.postMessage({kind:"progress",phase:"edition-header",completed:work,total:budget});} return true;\n        }), {progress:(completed,total)=>progress("edition-detect",completed,total)});\n        worker.postMessage({kind:"detected",edition});\n      } catch (failure) {\n        const detail=failure instanceof Error?failure.message:String(failure);\n        const reason=failure instanceof IfcProbeEncodingError?"encoding":detail==="part21: work limit"?"work-limit":detail==="Unsupported or ambiguous FILE_SCHEMA"?"unsupported":"malformed";\n        worker.postMessage({kind:"detect-error",reason,detail});\n      }\n      return;\n    }\n    if (data.kind === "open") return await open(data);')
  s=rep(s,'worker.postMessage({ kind: "error", message: failure instanceof Error ? failure.message : String(failure) });','worker.postMessage({ kind: "error", message: failure instanceof Error ? failure.message : String(failure), ...(failure instanceof IfcProbeEncodingError ? {encoding:true} : {}) });')
 if name=='app.ts':
  s=rep(s,'encoding: "The IFC file contains invalid UTF-8",','encoding: "The IFC file contains invalid UTF-8", editionMalformed: "The IFC header is malformed", editionLimit: "The IFC header exceeds the parsing limit", editionUnsupported: "The IFC schema is unsupported or ambiguous", editionDetect: "Reading IFC header", editionHeader: "Checking IFC header",')
  s=rep(s,'encoding: "Die IFC-Datei enthält ungültiges UTF-8",','encoding: "Die IFC-Datei enthält ungültiges UTF-8", editionMalformed: "Der IFC-Header ist fehlerhaft", editionLimit: "Der IFC-Header überschreitet das Verarbeitungslimit", editionUnsupported: "Das IFC-Schema wird nicht unterstützt oder ist mehrdeutig", editionDetect: "IFC-Header wird gelesen", editionHeader: "IFC-Header wird geprüft",')
  s=rep(s,'else if (failure instanceof InvalidIfcEncoding) setStatus("encoding");','else if (failure instanceof InvalidIfcEncoding) setStatus("encoding");\n      else if (failure instanceof IfcEditionDetectError) setStatus(failure.reason === "work-limit" ? "editionLimit" : failure.reason === "unsupported" ? "editionUnsupported" : failure.reason === "encoding" ? "encoding" : "editionMalformed");')
  s=rep(s,'setStatus(kind === "opening" && phase === "prototype-preview" ? "preview" : kind, total > 0 ? completed + " / " + total : "");','setStatus(kind === "opening" && phase === "prototype-preview" ? "preview" : kind === "opening" && phase === "edition-detect" ? "editionDetect" : kind === "opening" && phase === "edition-header" ? "editionHeader" : kind, total > 0 ? completed + " / " + total : "");')
  s=rep(s,'createBlankIfc, detectIfcEdition, EditionSession','createBlankIfc, detectIfcEditionAsync, IfcEditionDetectError, EditionSession')
  s=rep(s,'type OpenInput = { text: string; original?: Blob;','type OpenInput = { text?: string; original?: Blob;')
  a='''    const { text, draft } = input;
    const edition = detectIfcEdition(text);
    if (draft && draft.edition !== edition) throw new Error("The draft edition does not match the retained IFC");
    const original = input.original ?? new Blob([text]);'''
  b='''    const { draft } = input;
    if (input.text === undefined && input.original === undefined) throw new Error("Missing IFC source");
    const original = input.original ?? new Blob([input.text!]);
    let edition: Awaited<ReturnType<typeof detectIfcEditionAsync>>;
    try { edition = await detectIfcEditionAsync(original, control); }
    catch (failure) {
      if (control.signal.aborted) throw failure;
      if (failure instanceof IfcEditionDetectError && failure.reason === "encoding") throw new InvalidIfcEncoding();
      if (input.text === undefined) await readIfcUtf8(original.stream(), original.size, control);
      throw failure;
    }
    const text = input.text ?? await readIfcUtf8(original.stream(), original.size, control);
    if (draft && draft.edition !== edition) throw new Error("The draft edition does not match the retained IFC");'''
  s=rep(s,a,b)
  s=rep(s,'    const text = await readIfcUtf8(opened.source.stream(), opened.source.size, control);\n    return { text, original: opened.source, filename: opened.name };','    return { original: opened.source, filename: opened.name };')
  s=rep(s,'    const text = await readIfcUtf8(draft.source.stream(), draft.source.size, control);\n    return { text, original: draft.source, filename: draft.filename, draft, binding };','    return { original: draft.source, filename: draft.filename, draft, binding };')
 return s
patch=[]
for path,digest in pins.items():
 p=Path(path);raw=p.read_bytes()
 if hashlib.sha256(raw).hexdigest()!=digest:raise ValueError(f'preimage changed: {path}')
 old=raw.decode();new=edit(p.name,old);patch.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path))
(T/'ifc-edition-probe-v2.patch').write_text(''.join(patch))
