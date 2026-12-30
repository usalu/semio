from pathlib import Path
from difflib import unified_diff
import hashlib,json
T=Path(__file__).parent
base=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype")
pins=json.loads((T/"ifc-worker-bootstrap-pins.json").read_text())
def rep(s,a,b,n=1):
 if s.count(a)!=n:raise ValueError(f"anchor expected {n}, found {s.count(a)}: {a}")
 return s.replace(a,b)
def edit(n,s):
 if n=="edition.ts":
  s=rep(s,'export type EditionRequest =\n','export type EditionRequest =\n  | { kind: "detect-ready" }\n')
  s=rep(s,'export type EditionMessage =\n','export type EditionMessage =\n  | { kind: "detect-ready" }\n')
  s=rep(s,'export interface IfcProbeControl {signal?:AbortSignal;progress?:(completed:number,total:number)=>void}','export interface IfcProbeControl {signal?:AbortSignal;progress?:(completed:number,total:number)=>void;maxPrefix?:number}')
  s=rep(s,' const size=source.size;let end=Math.min(size,65536),last:unknown;',' const size=source.size,limit=Math.min(size,control.maxPrefix??size);if(!Number.isSafeInteger(limit)||limit<0)throw new Error("ifc.edition.prefix-limit");let end=Math.min(limit,65536),last:unknown;')
  s=rep(s,'  await new Promise<void>(resolve=>setTimeout(resolve,0));control.signal?.throwIfAborted();','  if(end===limit&&limit<size)throw new IfcWorkerUnavailableError("IFC header exceeds local worker fallback limit");\n  await new Promise<void>(resolve=>setTimeout(resolve,0));control.signal?.throwIfAborted();')
  s=rep(s,'const next=Math.min(size,Math.max(end+1,end*2));','const next=Math.min(limit,Math.max(end+1,end*2));')
  marker='/** 🧵 Probe the source Blob in the existing disposable worker. */';i=s.index(marker);s=s[:i]+(T/'ifc-worker-bootstrap-runtime.ts').read_text()
 if n=="edition-worker.ts":
  s=rep(s,'import { detectIfcEdition, probeIfcEdition } from "./edition.ts";','import { detectIfcEdition, probeIfcEdition, ifcEditionFailureReason } from "./edition.ts";')
  s=rep(s,'    if (data.kind === "detect") {','    if (data.kind === "detect-ready") { worker.postMessage({ kind: "detect-ready" }); return; }\n    if (data.kind === "detect") {')
  s=rep(s,'const reason=failure instanceof IfcUtf8Error?"encoding":detail==="part21: work limit"?"work-limit":detail==="Unsupported or ambiguous FILE_SCHEMA"?"unsupported":"malformed";','const reason=ifcEditionFailureReason(failure);')
 if n=="app.ts":
  s=rep(s,'detectIfcEditionAsync, IfcEditionDetectError, EditionSession','detectIfcEditionAsync, IfcEditionDetectError, IfcWorkerUnavailableError, EditionSession')
  a='      else if (failure instanceof IfcEditionDetectError)';s=rep(s,a,'      else if (failure instanceof IfcWorkerUnavailableError) setStatus("error", locale === "de" ? "Der IFC-Worker ist nicht verfügbar." : "The IFC worker is unavailable.");\n'+a)
 return s
patch=[]
for n in ["edition.ts","edition-worker.ts","app.ts"]:
 p=base/n;raw=p.read_bytes();assert hashlib.sha256(raw).hexdigest()==pins[str(p)],p
 old=raw.decode();new=edit(n,old);patch.extend(unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
(T/"ifc-worker-bootstrap.patch").write_text("".join(patch))
