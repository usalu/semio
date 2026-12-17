"""🪟 Align the staged Editor handoff to the authoritative reassembly API and current owner."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

root=Path(__file__).parent/"🗑️generated"
source=root/"editor-frame-handoff-stage-dec13.zip"
receiver=root/"editor-verified-lane-seam-dec13.zip"
base_capture=root/"editor-split-lanes-peer-dec13.zip"
with ZipFile(source) as archive:
    handoff=json.loads(archive.read("stage.json"))
    view=archive.read("surface-views.tsx").decode()
assert sha256(view.encode()).hexdigest()=="72d60743136b330ade1c0a9947e6bb7e6270808de5e44cf2c2016d2f0b5ee2ff"
with ZipFile(receiver) as archive:
    receivermeta=json.loads(archive.read("stage.json"))
    hook=archive.read("receive.ts").decode()
assert sha256(hook.encode()).hexdigest()==handoff["requiresReceiverSha256"]
with ZipFile(base_capture) as archive:
    capture=json.loads(archive.read("manifest.json"))
    heads=dict(capture["entries"])
    heads.update((row["path"],row) for row in sorted(capture["matches"],key=lambda row:row["hlc"]))
    view_path,=(path for path,row in heads.items() if row.get("sha256")==handoff["baseSha256"])
    assert heads[receivermeta["path"]]["sha256"]==receivermeta["sourceSha256"]

def replace(text,old,new):
    assert text.count(old)==1,old[:150]
    return text.replace(old,new)

view=replace(view,'import { type SceneLaneRef } from "@semio-tech/framework";','import { type Canvas2dScene, type SceneLaneRef, canvas2dSceneFromLanes, sceneFromLanes, sceneOverlayLaneText } from "@semio-tech/framework";')
view=replace(view,'renderComponentSceneHost, surfaceKindSceneFromLanes, surfaceKindSceneLanes','renderComponentSceneHost, surfaceKindSceneLanes')
view=replace(view,'surfaceLaneTexts, surfaceSceneLaneText, utf8ByteLength','surfaceLaneTexts, surfaceSceneLaneText')
view=replace(view,r''' const wire=surfaceSceneLaneText(state,root),at=wire.indexOf("\n");
 if(at<1) return undefined;
 const header=wire.slice(0,at),payload=wire.slice(at+1);
 if(header!==String(utf8ByteLength(payload)))return undefined;''',
                  ' const payload = sceneOverlayLaneText(surfaceSceneLaneText(state, root));\n if (payload === undefined) return undefined;')
view=replace(view,'function canvasFrameHandoff(record:any,store:any,texts:ReadonlyMap<string,string>,verified:ReadonlyMap<string,Proof>) {',
                  'function canvasFrameHandoff(record: UiNodeRecord, store: UiDocumentStore, texts: ReadonlyMap<string, string>, verified: ReadonlyMap<string, Proof>) {')
view=replace(view,'(record.children??[]).map((id:any)=>state.nodes.get(id)).filter((node:any)=>node?.key===prefix+"overlayLayers")',
                  '(record.children ?? []).map(id => state.nodes.get(id)).filter(node => node?.key === prefix + "overlayLayers")')
view=replace(view,' const root=roots[0],stack=[...(root.children??[])],seen=new Set();',
                  ' const root = roots[0];\n if (!root || root.component.type !== "container") return undefined;\n const stack = [...(root.children ?? [])], seen = new Set<number>();')
view=replace(view,' while(stack.length){const id=stack.pop();if(seen.has(id) || seen.size>=16384)return undefined;seen.add(id);const child=state.nodes.get(id);if(!child || !["container","text"].includes(child.component.type))return undefined;stack.push(...(child.children??[]));}',
                  ' while (stack.length) {\n   const id = stack.pop();\n   if (id === undefined || seen.has(id) || seen.size >= 16384) return undefined;\n   seen.add(id);\n   const child = state.nodes.get(id);\n   if (!child || (child.component.type !== "container" && child.component.type !== "text")) return undefined;\n   stack.push(...(child.children ?? []));\n }')
view=replace(view,' if(!Array.isArray(value) && (!value || typeof value!=="object" || (value as any).kind!=="canvas-frame-v1" || (value as any).baseHash!==layers.hash))return undefined;',
                  ' if (!Array.isArray(value) && (!value || typeof value !== "object" || !("kind" in value) || value.kind !== "canvas-frame-v1" || !("baseHash" in value) || value.baseHash !== layers.hash)) return undefined;')
view=replace(view,'      const { canvasFrame: _untrustedCanvasFrame, ...scene } = surfaceKindSceneFromLanes(component.kind, spine, resolved);',
'''      const { canvasFrame: _untrustedCanvasFrame, ...committedSpine } = spine;
      if (component.kind !== "canvas-2d") return sceneFromLanes(committedSpine, resolved, lanes);
      if (!verified.has(prefix + "layers") || !verified.has(prefix + "rasterSources")) {
        return canvas2dSceneFromLanes(committedSpine as unknown as Canvas2dScene, resolved);
      }
      resolved.delete(prefix + "overlayLayers");
      const { overlayLayersJson: _inlineOverlay, ...base } = committedSpine;
      const scene = sceneFromLanes(base, resolved, lanes);''')
old='  const plans = windowId && setFormPage ? findSceneLaneResources(record, store.getState(), declared, lanes, windowId) : [];'
hook=replace(hook,old,'''  const sameOwner = owner.current.store === store && owner.current.windowId === windowId
    && owner.current.key === record.key && owner.current.id === record.id;
'''+old)
hook=replace(hook,'    return entry?.hash !== plan.ref.hash || entry.identity !== laneIdentity(plan);',
                  '    return !sameOwner || entry?.hash !== plan.ref.hash || entry.identity !== laneIdentity(plan);')
hook=replace(hook,'    if (owner.current.store !== store || owner.current.windowId !== windowId || owner.current.key !== record.key || owner.current.id !== record.id) {',
                  '    if (!sameOwner) {')
hook=replace(hook,'  }, [store, windowId, record.key]);','  }, [store, windowId, record.key, record.id]);')
begin=hook.index('  const texts = new Map<string, string>();')
end=hook.index('  const progress = ',begin)
hook=hook[:begin]+'''  const texts = new Map<string, string>();
  const verified = new Map<string, { readonly hash: string; readonly bytes: number; readonly identity: string; readonly windowId: string; readonly surfaceKey: string; readonly surfaceId: UiNodeRecord["id"]; readonly store: UiDocumentStore }>();
  if (sameOwner && windowId) {
    for (const current of plans) {
      const entry = collected.get(current.bodyKey);
      if (plans.filter(candidate => candidate.bodyKey === current.bodyKey).length !== 1 || declared.filter(ref => ref.lane === current.ref.lane).length !== 1) continue;
      if (entry?.text === undefined || entry.hash !== current.ref.hash || entry.identity !== laneIdentity(current)) continue;
      texts.set(current.bodyKey, entry.text);
      verified.set(current.bodyKey, { hash: current.ref.hash, bytes: current.ref.bytes, identity: entry.identity, windowId, surfaceKey: record.key, surfaceId: record.id, store });
    }
  }
'''+hook[end:]
hook=replace(hook,'received.identity === identity ? received.bytes : 0','sameOwner && received.identity === identity ? received.bytes : 0')
hook=replace(hook,'  const failed = plans.some(plan => {','  const failed = sameOwner && plans.some(plan => {')
guards={view_path:handoff["baseSha256"],receivermeta["path"]:receivermeta["sourceSha256"]}
stage={"id":"draw-editor-composed-surface-dec13","title":"Assemble Retained Editor Frames for the Current Surface Owner","bases":guards,"deletes":[]}
bodies={view_path:view,receivermeta["path"]:hook}
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    archive.writestr(ZipInfo("stage.json"),json.dumps(stage,ensure_ascii=False),compress_type=ZIP_DEFLATED)
    for path,body in sorted(bodies.items()):
        archive.writestr(ZipInfo("tree/"+path),body,compress_type=ZIP_DEFLATED)
(root/"draw-editor-composed-surface-dec13.json").write_text(json.dumps({path:{"sha":sha256(body.encode()).hexdigest(),"body":body} for path,body in bodies.items()},ensure_ascii=False))
print(json.dumps({"archive":sha256(out.read_bytes()).hexdigest(),"view":sha256(view.encode()).hexdigest(),"receiver":sha256(hook.encode()).hexdigest()}))
