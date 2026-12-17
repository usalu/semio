"""📨 Stage authenticated quiet typed-download notice without changing live files."""
from pathlib import Path
from zipfile import ZipFile
import difflib,hashlib,json,sys
ticket=Path(__file__).resolve().parent;g=ticket/"🗑️generated";stage=g/"wgpu-typed-download-signed-package-dec13.zip"
assert hashlib.sha256(stage.read_bytes()).hexdigest()=="bdfaa32744bd678e0ff85cd4afffd7c9bdd0e3639ddd9689bf73939338d2a8c4"
peer=g/"wgpu-typed-download-signed-package-dec13-quietnotice-dependencies-peer.zip"
msg="🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🟦️.ts";wire="🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";reconcile="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🩹️ui-patch-reconciliation/🟦️.ts"
with ZipFile(stage) as z,ZipFile(peer) as c:
 cap=json.loads(c.read("manifest.json"))
 def source(p):
  n="tree/"+p
  if n in z.namelist():return z.read(n).decode()
  row=cap["effective"][p];assert row["operation"]=="put"
  return c.read("peer/"+row["sha256"]).decode()
 old={p:source(p) for p in (msg,wire,reconcile)}
 def once(s,a,b):
  assert s.count(a)==1,a
  return s.replace(a,b)
 m=old[msg];a='  | (BrowserActorActionResultV1 & { readonly clientInstanceId: string })'
 m=once(m,a,'  | { readonly kind: "browser-actor-typed-download"; readonly scope: DocumentScope; readonly clientInstanceId: string; readonly verifiedSurfaceId: string; readonly activationGeneration: string; readonly instanceId: 0; readonly notice: readonly number[] }\n'+a)
 w=old[wire];a='import { parseBrowserActorActionRequestV1, parseBrowserActorActionResultV1 } from "../../🌐️browser-bundle/🎯️action-handoff/🟦️.ts";'
 w=once(w,a,a+'\nimport { decodeBrowserActorHostEffectsV1 } from "../../🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts";')
 a='  if (parsed.kind === "browser-actor-action-result") {'
 branch='''  if (parsed.kind === "browser-actor-typed-download") {
    if (Object.keys(parsed).sort().join(",") !== "activationGeneration,clientInstanceId,instanceId,kind,notice,scope,verifiedSurfaceId") throw new Error("backbone worker: invalid typed download fields");
    const row = parsed.scope as Record<string, unknown> | undefined;
    const documentId = row === undefined ? null : workerWireIdV1(row.documentId);
    const scope = documentId === null ? null : workerWireScopeV1(parsed.scope, documentId);
    const clientInstanceId = workerWireClientInstanceIdV1(parsed.clientInstanceId);
    const verifiedSurfaceId = workerWireIdV1(parsed.verifiedSurfaceId);
    const activationGeneration = typeof parsed.activationGeneration === "string" && /^[1-9][0-9]{0,19}$/u.test(parsed.activationGeneration) && BigInt(parsed.activationGeneration) <= 0xffffffffffffffffn ? parsed.activationGeneration : null;
    if (scope === null || clientInstanceId === null || verifiedSurfaceId === null || activationGeneration === null || parsed.instanceId !== 0) throw new Error("backbone worker: invalid typed download owner");
    const effects = decodeBrowserActorHostEffectsV1([parsed.notice]);
    if (effects.length !== 1 || !("downloadTypedOperation" in effects[0]!)) throw new Error("backbone worker: invalid typed download notice");
    return { kind: "browser-actor-typed-download", scope, clientInstanceId, verifiedSurfaceId, activationGeneration, instanceId: 0, notice: parsed.notice as readonly number[] };
  }
'''
 w=once(w,a,branch+a)
 r=old[reconcile];r='import { encodeSignedTypedDownloadV1 } from "@semio-tech/framework/browser-bundle/action-handoff/publication";\n'+r
 a='  private readonly session: ReservationSession;';r=once(r,a,a+'\n  private readonly quietDownloadEmitted = new WeakSet<object>();')
 a='        if (captured === null) return { moreWork: browserActorRecord(browserActorTurnResult(value).status, "document browser actor: invalid render status").tag === "more-work", mutations };'
 replacement='''        if (captured === null) {
          {
            assertCurrent();
            const fields = this.session.lease.fields();
            for (const row of this.session.typedDownloads.pending()) {
              if (this.quietDownloadEmitted.has(row)) continue;
              post({ kind: "browser-actor-typed-download", scope: { ...fields.scope }, clientInstanceId: this.session.artifact.openClientInstanceId, verifiedSurfaceId: fields.surface.surfaceId, activationGeneration: this.session.generation.toString(), instanceId: 0, notice: encodeSignedTypedDownloadV1(row) });
              this.quietDownloadEmitted.add(row);
            }
          }
          return { moreWork: browserActorRecord(browserActorTurnResult(value).status, "document browser actor: invalid render status").tag === "more-work", mutations };
        }'''
 r=once(r,a,replacement)
 new={msg:m,wire:w,reconcile:r};lines=[]
 for p in (msg,wire,reconcile):lines+=difflib.unified_diff(old[p].splitlines(keepends=True),new[p].splitlines(keepends=True),fromfile="a/"+p,tofile="b/"+p)
 (ticket/"signed-quiet-notice-dec13.guarded.patch").write_text("".join(lines))
 (ticket/"signed-quiet-notice-dec13.guards.json").write_text(json.dumps({p:hashlib.sha256(old[p].encode()).hexdigest() for p in old},ensure_ascii=False,indent=2))
 if len(sys.argv)>1:
  out=Path(sys.argv[1]);out.mkdir(exist_ok=True)
  for name,p in [("messages.ts",msg),("wire.ts",wire),("reconcile.ts",reconcile)]: (out/name).write_text(new[p])
 print("patch",len(lines),"lines")
