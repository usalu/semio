from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import json
root = Path.cwd()
ticket = Path(__file__).parent
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/⚛️receive/🟦️.ts"
raw = source.read_bytes()
assert sha256(raw).hexdigest() == "e71ea4401fb8979bbfb716a163af0351d91da061dfc62f5b6d38f04ab1a767a5"
text = raw.decode()
old = "  const progress = plan ? { received: received.identity === identity ? received.bytes : 0, total: plan.ref.bytes } : undefined;"
new = """  const verified = new Map<string, { readonly hash: string; readonly bytes: number; readonly identity: string; readonly windowId: string; readonly surfaceKey: string; readonly surfaceId: UiNodeRecord["id"]; readonly store: UiDocumentStore }>();
  if (owner.current.store === store && owner.current.windowId === windowId && owner.current.key === record.key && owner.current.id === record.id && windowId) {
    for (const current of plans) {
      const entry = collected.get(current.bodyKey);
      if (plans.filter(candidate => candidate.bodyKey === current.bodyKey).length !== 1 || declared.filter(ref => ref.lane === current.ref.lane).length !== 1) continue;
      if (entry?.text !== undefined && entry.hash === current.ref.hash && entry.identity === laneIdentity(current)) verified.set(current.bodyKey, { hash: current.ref.hash, bytes: current.ref.bytes, identity: entry.identity, windowId, surfaceKey: record.key, surfaceId: record.id, store });
    }
  }
  const progress = plan ? { received: received.identity === identity ? received.bytes : 0, total: plan.ref.bytes } : undefined;"""
assert text.count(old) == 1
text = text.replace("useRef({ store, windowId, key: record.key })", "useRef({ store, windowId, key: record.key, id: record.id })").replace("owner.current.key !== record.key)", "owner.current.key !== record.key || owner.current.id !== record.id)").replace("owner.current = { store, windowId, key: record.key };", "owner.current = { store, windowId, key: record.key, id: record.id };").replace(old, new).replace("  return { texts, progress, failed, incompleteMarkers };", "  return { texts, verified, progress, failed, incompleteMarkers };")
out = ticket / "🗑️generated/editor-verified-lane-seam-dec13.zip"
with ZipFile(out, "w", ZIP_DEFLATED) as z:
 z.writestr("receive.ts", text)
 z.writestr("stage.json", json.dumps({"path": str(source.relative_to(root)), "sourceSha256": sha256(raw).hexdigest(), "candidateSha256": sha256(text.encode()).hexdigest()}, ensure_ascii=False))
print(out, sha256(text.encode()).hexdigest())
