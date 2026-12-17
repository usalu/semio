"""📦 Stage the typed host boundary over the immutable batched scene candidate."""
from pathlib import Path
import hashlib,zipfile,json
ticket=Path(__file__).resolve().parent
root=Path.cwd()
generated=ticket/"🗑️generated"
parent=generated/"wgpu-mounted-draw-scene-identity-batched-dec13.zip"
assert hashlib.sha256(parent.read_bytes()).hexdigest()=="0881b35f31edb3d63023274a712eb025361df3e5d563ddb2ac271d1e42ced6b5"
base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
router=base/"🔌️PluginRuntime/📬️typed-result/🟦️.ts"
router_test=base/"🔌️PluginRuntime/📬️typed-result/typed-download.test.ts"
drain=base/"📤️SegmentedDownload/🟦️.ts"
drain_test=base/"📤️SegmentedDownload/typed-custody.test.ts"
capture=generated/"wgpu-mounted-draw-scene-identity-batched-dec13-hostcanonical-dependencies-peer.zip"
with zipfile.ZipFile(parent) as z, zipfile.ZipFile(capture) as peer:
 manifest=json.loads(z.read("stage.json")); captured=json.loads(peer.read("manifest.json"))
 def load(p):
  n="tree/"+str(p)
  if n in z.namelist(): return z.read(n).decode()
  row=captured["effective"].get(str(p),{})
  assert row.get("operation")=="put",p
  return peer.read("peer/"+row["sha256"]).decode()
 a=load(router)
 old='effect: { tag: "download-media-export", val: { filename: metadata[0], mimeType: metadata[1], data: String(token.operation), encoding: `${SEGMENTED_DOWNLOAD_MARKER_PREFIX}${metadata[2] ?? "identity"}` } }'
 new='effect: { tag: "download-typed-operation", val: { filename: metadata[0], mimeType: metadata[1], encoding: metadata[2] ?? "identity", origin: { ...token } } }'
 assert a.count(old)==1
 a=a.replace(old,new).replace('import { SEGMENTED_DOWNLOAD_MARKER_PREFIX } from "../../📤️SegmentedDownload/🟦️.ts";\n', "")
 b=load(router_test).replace('tag: "download-media-export", val: { filename: fixture.filename, mimeType: fixture.mime, data: String(fixture.operation) }','tag: "download-typed-operation", val: { filename: fixture.filename, mimeType: fixture.mime, origin: { receiver: fixture.receiver, operation: BigInt(fixture.operation), generation: BigInt(fixture.generation), sequence: fixture.sequence, attempt: fixture.attempt } }').replace('["download-media-export"]','["download-typed-operation"]')
 c=load(drain)
 if "function asciiChunk(" not in c:
  anchor="function decodeBase64Block("
  assert c.count(anchor)==1
  c=c.replace(anchor, 'function asciiChunk(chunk: Uint8Array): string { let value = ""; for (const byte of chunk) { if (byte > 0x7f) throw new Error("segmented-download-base64-invalid"); value += String.fromCharCode(byte); } return value; }\n\n'+anchor)
 c += "\n"+(ticket/"typed-download-host-adapter-dec13.ts").read_text()
 d=(ticket/"typed-download-host-adapter-dec13.test.ts").read_text()
 bridge=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts")
 worker=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts")
 messages=Path("🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📨️messages/🟦️.ts")
 client=Path("🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🟦️.ts")
 e=load(bridge); anchor='    takeSegmentedDownloadChunk: async (instanceId, operationId) => optionValue(await jobs.takeSegmentedDownloadChunk(instanceId, operationId)),'
 assert e.count(anchor)==1
 e=e.replace(anchor,'    readTypedDownload: async (origin, budget) => fundedJob(budget, funds => funds.readTypedDownload(jobs, origin)),\n    retireTypedDownload: async (origin, budget) => fundedJob(budget, funds => funds.retireTypedDownload(jobs, origin), true),\n'+anchor)
 f=load(worker); anchor='["turn", "codec", "frame"].includes(kind)';assert f.count(anchor)==1;f=f.replace(anchor,'["turn", "codec", "frame", "readTypedDownload", "retireTypedDownload"].includes(kind)')
 anchor='      case "takeSegmentedDownloadChunk": {';assert f.count(anchor)==1
 f=f.replace(anchor,'      case "readTypedDownload":\n      case "retireTypedDownload": {\n        const token = msg.origin;\n        if (!token || !Number.isInteger(token.receiver) || token.receiver < 0 || token.receiver > 0xffffffff || typeof token.operation !== "bigint" || token.operation <= 0n || token.operation > ((1n << 64n) - 1n) || typeof token.generation !== "bigint" || token.generation < 0n || token.generation > ((1n << 64n) - 1n) || !Number.isInteger(token.sequence) || token.sequence < 0 || token.sequence > 0xffffffff || !Number.isInteger(token.attempt) || token.attempt < 0 || token.attempt > 255) throw new Error("typed-download-origin-invalid");\n        const result = kind === "readTypedDownload" ? await actor.api.readTypedDownload(token, msg.budget) : await actor.api.retireTypedDownload(token, msg.budget);\n        reply(requestId, result, undefined, beat("turn-step"));\n        break;\n      }\n'+anchor)
 g=load(messages);g='import type { TypedOperationToken } from "../../🖼️wire-turn/🟦️.ts";\n'+g
 anchor='  | { readonly kind: "takeSegmentedDownloadChunk";';assert g.count(anchor)==1
 g=g.replace(anchor,'  | { readonly kind: "readTypedDownload" | "retireTypedDownload"; readonly requestId: string; readonly actorId: string; readonly activationGeneration: bigint; readonly origin: TypedOperationToken; readonly budget: ShardJobBudget }\n'+anchor)
 h=load(client);h='import type { TypedOperationToken } from "../🖼️wire-turn/🟦️.ts";\n'+h
 anchor='  async checkpoint(actorId: string): Promise<Uint8Array> {';assert h.count(anchor)==1
 h=h.replace(anchor,'  async typedDownloadCall(kind: "readTypedDownload" | "retireTypedDownload", activation: ShardActorActivationLease, origin: TypedOperationToken, budget: ShardJobBudget): Promise<unknown> {\n    if (!capturedActivationMatches(activation, this)) throw new Error("actor-lifecycle.activation-mismatch");\n    activation.assertActive();\n    const slot = this.requireShard(activation.actorId), requestId = this.nextRequestId();\n    return this.send(slot, { kind, requestId, actorId: activation.actorId, activationGeneration: activation.activationGeneration, origin: { ...origin }, budget }, requestId);\n  }\n\n'+anchor)
 friendly=base/"🔌️PluginRuntime/🪟️retained-ui-patch/🟦️.ts"
 j=load(friendly); anchor='    case "download-media-export":\n      return wireDownloadMediaExport(effect);'
 assert j.count(anchor)==1
 j=j.replace(anchor,'    case "download-typed-operation":\n      throw new Error("typed-download-host-route-unavailable");\n'+anchor)
 changes={"tree/"+str(k):v.encode() for k,v in {router:a,router_test:b,drain:c,drain_test:d,bridge:e,worker:f,messages:g,client:h,friendly:j}.items()}
 for name,data in changes.items():
  path=name.removeprefix("tree/")
  if path not in manifest["bases"]:
   row=captured["effective"].get(path,{})
   manifest["bases"][path]=row.get("sha256") if row.get("operation")=="put" else None
  manifest["outputs"][path]=hashlib.sha256(data).hexdigest()
 out=generated/"wgpu-draw-typed-host-custody-canonical-dec13.zip"
 with zipfile.ZipFile(out,"w",compression=zipfile.ZIP_DEFLATED) as target:
  for item in z.infolist():
   if item.filename != "stage.json" and item.filename not in changes: target.writestr(item,z.read(item.filename))
  for name,data in changes.items(): target.writestr(name,data)
  target.writestr("stage.json",json.dumps(manifest,ensure_ascii=False))
 print(out,hashlib.sha256(out.read_bytes()).hexdigest(),flush=True)
