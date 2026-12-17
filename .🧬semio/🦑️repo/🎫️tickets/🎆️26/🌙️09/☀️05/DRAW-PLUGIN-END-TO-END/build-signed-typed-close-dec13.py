"""🏁 Stage captured-lifetime typed-download close notice."""
from pathlib import Path
from zipfile import ZipFile
import difflib,hashlib,json,sys
ticket=Path(__file__).resolve().parent;g=ticket/"🗑️generated";stage=g/"wgpu-typed-download-integrated-dec13.zip"
assert hashlib.sha256(stage.read_bytes()).hexdigest()=="72e8a5c4732d33feac14027339a0bcf7fb7ba81b6d799050111ac5fab0b3be80"
msg="🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🟦️.ts";wire="🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";base="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/";state=base+"🗃️state/🟦️.ts";helper=base+"📤️typed-download-close/🟦️.ts"
with ZipFile(stage) as z:
 old={p:z.read("tree/"+p).decode() for p in (msg,wire,state)};old[helper]=""
 def once(s,a,b):
  assert s.count(a)==1,a
  return s.replace(a,b)
 m=old[msg];a='  | { readonly kind: "browser-actor-typed-download";';m=once(m,a,'  | { readonly kind: "browser-actor-typed-download-closed"; readonly scope: DocumentScope; readonly clientInstanceId: string; readonly verifiedSurfaceId: string; readonly activationGeneration: string; readonly instanceId: 0 }\n'+a)
 w=old[wire];a='  if (parsed.kind === "browser-actor-typed-download") {';branch='''  if (parsed.kind === "browser-actor-typed-download-closed") {
    if (Object.keys(parsed).sort().join(",") !== "activationGeneration,clientInstanceId,instanceId,kind,scope,verifiedSurfaceId") throw new Error("backbone worker: invalid typed download close fields");
    const row = parsed.scope as Record<string, unknown> | undefined;
    const documentId = row === undefined ? null : workerWireIdV1(row.documentId);
    const scope = documentId === null ? null : workerWireScopeV1(parsed.scope, documentId);
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    const verifiedSurfaceId = workerWireIdV1(parsed.verifiedSurfaceId);
    const activationGeneration = typeof parsed.activationGeneration === "string" && /^[1-9][0-9]{0,19}$/u.test(parsed.activationGeneration) && BigInt(parsed.activationGeneration) <= 0xffffffffffffffffn ? parsed.activationGeneration : null;
    if (scope === null || clientInstanceId === null || verifiedSurfaceId === null || activationGeneration === null || parsed.instanceId !== 0) throw new Error("backbone worker: invalid typed download close owner");
    return { kind: "browser-actor-typed-download-closed", scope, clientInstanceId, verifiedSurfaceId, activationGeneration, instanceId: 0 };
  }
'''
 w=once(w,a,branch+a)
 s=old[state];a='  readonly windowKindId: string;';s=once(s,a,a+'\n  readonly typedDownloadCloseOwner: Readonly<{ scope: Readonly<{ spaceId: string; documentId: string }>; clientInstanceId: string; verifiedSurfaceId: string; activationGeneration: string; instanceId: 0 }>;')
 a='    this.generation = nextGeneration();';s=once(s,a,a+'\n    this.typedDownloadCloseOwner = Object.freeze({ scope: this.scope, clientInstanceId: artifact.openClientInstanceId, verifiedSurfaceId: fields.surface.surfaceId, activationGeneration: this.generation.toString(), instanceId: 0 });')
 h='''import type { ReservationSession } from "../🗃️state/🟦️.ts";
import { post } from "../../🧾️document-state/🟦️.ts";
const published = new WeakSet<ReservationSession>();
/** 🏁 Publishes only when the caller has confirmed paid close for this captured lifetime. */
export function publishTypedDownloadClose(session: ReservationSession): void {
  if (published.has(session)) return;
  post({ kind: "browser-actor-typed-download-closed", ...session.typedDownloadCloseOwner });
  published.add(session);
}
'''
 new={msg:m,wire:w,state:s,helper:h};lines=[]
 for p in (msg,wire,state,helper):lines+=difflib.unified_diff(old[p].splitlines(keepends=True),new[p].splitlines(keepends=True),fromfile="a/"+p,tofile="b/"+p)
 (ticket/"signed-typed-close-dec13.guarded.patch").write_text("".join(lines))
 (ticket/"signed-typed-close-dec13.guards.json").write_text(json.dumps({p:(hashlib.sha256(old[p].encode()).hexdigest() if old[p] else None) for p in old},ensure_ascii=False,indent=2))
 if len(sys.argv)>1:
  out=Path(sys.argv[1]);out.mkdir(exist_ok=True)
  for name,p in [("messages.ts",msg),("wire.ts",wire),("state.ts",state),("helper.ts",helper)]: (out/name).write_text(new[p])
 print("patch",len(lines),"lines")
