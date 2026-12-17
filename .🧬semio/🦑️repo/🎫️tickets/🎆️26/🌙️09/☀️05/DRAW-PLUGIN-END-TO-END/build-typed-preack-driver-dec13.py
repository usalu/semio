"""🪪 Build guarded source-only pre-ACK capture and captured-wake changes."""
from pathlib import Path
from zipfile import ZipFile
import difflib,hashlib,json,sys,os
ticket=Path(__file__).resolve().parent;g=ticket/"🗑️generated"
stage=g/"wgpu-draw-typed-host-custody-token-import-dec13.zip"
assert hashlib.sha256(stage.read_bytes()).hexdigest()=="d1bf415c3822d0efed6f979b894226492b1a663dd5e68c0a97805a4324f0a485"
peer=g/"wgpu-draw-typed-host-custody-canonical-dec13-ordinary2-dependencies-peer.zip"
b="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/"
router=b+"📬️typed-result/🟦️.ts";module=b+"🧩️module-loader/🟦️.ts";turn=b+"🚚️handle-turn-drive/🟦️.ts"
with ZipFile(stage) as z,ZipFile(peer) as c:
 captured=json.loads(c.read("manifest.json"));
 def source(path):
  n="tree/"+path
  if n in z.namelist():return z.read(n).decode()
  row=captured["effective"][path];assert row["operation"]=="put"
  return c.read("peer/"+row["sha256"]).decode()
 originals={p:source(p) for p in (router,module,turn)}
 def once(s,old,new):
  assert s.count(old)==1,old
  return s.replace(old,new)
 token_source=Path("🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts")
 def token_import(path): return os.path.relpath(token_source,Path(path).parent)
 r=originals[router]
 r=once(r,'import { type TypedOperationToken, typedOperationDiagnosticFragment } from "@semio-tech/framework/actor/wire-turn";','import { typedOperationDiagnosticFragment } from "@semio-tech/framework/actor/wire-turn";\nimport type { TypedOperationToken } from "'+token_import(router)+'";')
 r='import type { TypedDownloadPort } from "../../📤️SegmentedDownload/🟦️.ts";\n'+r
 anchor='export const TYPED_OPERATION_DOWNLOAD_CAPACITY = 32;'
 r=once(r,anchor,anchor+'\nexport const typedDownloadPortsByActor = new Map<string, (token: TypedOperationToken) => TypedDownloadPort>();')
 old='private readonly settleFault: (receiver: number, operation: bigint, error: SemioFaultError) => boolean = settleOperationFault) {}'
 new='private readonly settleFault: (receiver: number, operation: bigint, error: SemioFaultError) => boolean = settleOperationFault, private readonly captureDownload?: (token: TypedOperationToken) => TypedDownloadPort) {}'
 r=once(r,old,new)
 old='    this.downloads.set(key, { token: { ...token }, ...next, delivered: false });'
 new='    if (!this.captureDownload) throw new Error("typed-download-port-unavailable");\n    const port = this.captureDownload(token);\n    const effect = { ...next.effect, val: { ...(next.effect.val as Record<string, unknown>), port } };\n    this.downloads.set(key, { token: { ...token }, ...next, effect, delivered: false });'
 r=once(r,old,new)
 r=once(r,'    router = new TypedOperationRouter();','    router = new TypedOperationRouter(undefined, undefined, undefined, undefined, token => { const capture = typedDownloadPortsByActor.get(actorId); if (!capture) throw new Error("typed-download-port-unavailable"); return capture(token); });')
 m='import type { TypedOperationToken } from "'+token_import(module)+'";\n'+originals[module]
 m=once(m,'import { withTypedOperationCall } from "../📬️typed-result/🟦️.ts";','import { withTypedOperationCall, typedDownloadPortsByActor } from "../📬️typed-result/🟦️.ts";\nimport { typedDownloadPortFromFundedCalls, type TypedDownloadReceipt, type TypedDownloadRead, type TypedDownloadRetirement } from "../../📤️SegmentedDownload/🟦️.ts";\nimport { DEFAULT_SHARD_BUDGET } from "../🛰️runtime-singletons/🟦️.ts";')
 old='        const activation = lease.activation;\n        const live = () =>'
 new='''        const activation = lease.activation;
        const budget = { fuel: BigInt(DEFAULT_SHARD_BUDGET.fuel), deadlineMs: DEFAULT_SHARD_BUDGET.wallMs };
        const port = typedDownloadPortFromFundedCalls({
          read: origin => shardClient.typedDownloadCall("readTypedDownload", activation, origin, budget) as Promise<TypedDownloadReceipt<TypedDownloadRead>>,
          retire: origin => shardClient.typedDownloadCall("retireTypedDownload", activation, origin, budget) as Promise<TypedDownloadReceipt<TypedDownloadRetirement>>,
          drive: () => turns.wakeTypedDownload(instanceId, activation),
        });
        typedDownloadPortsByActor.set(actorId, token => { if (token.receiver !== instanceId) throw new Error("typed-download-wrong-receiver"); activation.assertActive(); return port; });
        const live = () =>'''
 m=once(m,old,new)
 anchor='  const actorTimers = new Map<number, { actorId: string; dispose: () => void }>();'
 m=once(m,anchor,'  const typedPortOwners = new Map<number, (token: TypedOperationToken) => import("../../📤️SegmentedDownload/🟦️.ts").TypedDownloadPort>();\n  const releaseTypedPort = (instanceId: number, actorId: string) => { const owner = typedPortOwners.get(instanceId); if (owner && typedDownloadPortsByActor.get(actorId) === owner) typedDownloadPortsByActor.delete(actorId); typedPortOwners.delete(instanceId); };\n'+anchor)
 m=once(m,'        typedDownloadPortsByActor.set(actorId, token => { if (token.receiver !== instanceId) throw new Error("typed-download-wrong-receiver"); activation.assertActive(); return port; });','        const typedPort = (token: TypedOperationToken) => { if (token.receiver !== instanceId) throw new Error("typed-download-wrong-receiver"); activation.assertActive(); return port; };\n        typedPortOwners.set(instanceId, typedPort); typedDownloadPortsByActor.set(actorId, typedPort);')
 m=m.replace('releaseInstanceMaps(instanceId, actorId);','releaseTypedPort(instanceId, actorId); releaseInstanceMaps(instanceId, actorId);')
 t='import { typedDownloadRetirementOwner } from "../../📤️SegmentedDownload/🟦️.ts";\n'+originals[turn];anchor='  const openOriginalMediaIngress = (instanceId: number, issued: unknown) => {'
 t=once(t,anchor,(ticket/"typed-download-captured-wake-fragment-dec13.ts").read_text()+"\n"+anchor)
 t=once(t,'  return { runQueuedTurn, drainTypedOperations, openOriginalMediaIngress };','  return { runQueuedTurn, drainTypedOperations, openOriginalMediaIngress, wakeTypedDownload };')
 modified={router:r,module:m,turn:t}
 lines=[]
 for path in (router,module,turn):lines+=difflib.unified_diff(originals[path].splitlines(keepends=True),modified[path].splitlines(keepends=True),fromfile="a/"+path,tofile="b/"+path)
 (ticket/"typed-download-preack-driver-dec13.guarded.patch").write_text("".join(lines))
 (ticket/"typed-download-preack-driver-dec13.guards.json").write_text(json.dumps({p:hashlib.sha256(originals[p].encode()).hexdigest() for p in originals},ensure_ascii=False,indent=2))
 if len(sys.argv)>1:
  out=Path(sys.argv[1]);out.mkdir(exist_ok=True)
  for name,path in [("router.ts",router),("module.ts",module),("turn.ts",turn)]: (out/name).write_text(modified[path])
 print("patch",len(lines),"lines")
