import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {WORLD3D_SCENE_LANES, sceneFromLanes, sceneOverlayLaneText} from "@semio-tech/framework";
import {decodeScenePackValue} from "@semio-tech/framework/packs";
import {windowResourceTextDigest} from "@semio-tech/ui-contract/window-resource";
import {packedTextLeaf} from "../../../🔌️PluginRuntime/🧳️packed-text/🟦️.ts";
import {withSavedWindowSurfaceV1} from "./saved-picture.ts";
import type {OwnedUiSurfaceLease} from "../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import type {OwnedUiNodeReadSnapshot, OwnedUiReadSubscription, OwnedUiSceneRecordView, OwnedUiSceneTextView} from "@semio-tech/ui-contract/retained/read-lease";

type RecordV1 = Extract<ReturnType<OwnedUiSceneRecordView["advance"]>, {kind: "value"}>["value"];
type WorldViewV1 = Readonly<{schema: string; fields: RecordV1["fields"]; readRecord(source: number): Promise<RecordV1 | null>; readText(source: number): Promise<string | null>; readInlineScene(): Promise<Record<string, unknown> | null>}>;
const grant = Object.freeze({maxItems: 1, maxBytes: 4096});
const limits = schema.definitions.WorldPolicy.const;

/** 🌍️ Borrows one bounded, uniquely identified detached World3d scene until the callback settles. */
export async function withDetachedWorldSceneV1<T>(lease: OwnedUiSurfaceLease, signal: AbortSignal, use: (view: WorldViewV1) => Promise<T>): Promise<T | null> {
  const started = Date.now(); let steps = 0, bytes = 0;
  const live = () => !signal.aborted && !lease.signal.aborted && lease.current() && Date.now() - started < limits.milliseconds;
  const spend = (used: number) => { signal.throwIfAborted(); lease.signal.throwIfAborted(); if (!Number.isSafeInteger(used) || used < 0 || ++steps > limits.steps || (bytes += used) > limits.bytes || !live()) throw new Error("thumbnail.scene-budget"); };
  if (!live()) return null;
  const source = lease.source, revision = source.view.revision, root = source.view.root;
  if (!Number.isSafeInteger(root) || root === null) return null;
  let held: OwnedUiReadSubscription | null = null, selected: OwnedUiNodeReadSnapshot | null = null;
  const release = (read: OwnedUiReadSubscription) => source.unsubscribeNode(read);
  const readNode = async (id: number): Promise<{read: OwnedUiReadSubscription; snapshot: OwnedUiNodeReadSnapshot} | null> => {
    let read: OwnedUiReadSubscription | undefined, notify = () => {};
    const ready = new Promise<void>(resolve => {notify = resolve;});
    read = source.subscribeNode(id, () => notify());
    try {
      if (!read.snapshot && live()) {
        let timer: ReturnType<typeof setTimeout> | undefined;
        let stop = () => {};
        await Promise.race([ready, new Promise<void>(resolve => {stop = resolve; timer = setTimeout(resolve, Math.max(0, limits.milliseconds - (Date.now() - started))); signal.addEventListener("abort", stop, {once:true}); lease.signal.addEventListener("abort", stop, {once:true});})]).finally(() => {if (timer !== undefined) clearTimeout(timer); signal.removeEventListener("abort", stop); lease.signal.removeEventListener("abort", stop);});
      }
      const snapshot = read.snapshot;
      if (!snapshot || !live() || source.view.revision !== revision || snapshot.version !== revision) {release(read); return null;}
      return {read, snapshot};
    } catch (error) {release(read); throw error;}
  };
  try {
    const pending = [root as number], seen = new Set<number>();
    while (pending.length) {
      if (!live() || seen.size >= limits.nodes) return null;
      const id = pending.pop()!; if (seen.has(id)) return null; seen.add(id);
      const found = await readNode(id); if (!found) return null;
      const record = found.snapshot.record;
      if (!record || record.id !== id || pending.length + record.children.length + seen.size > limits.nodes) {release(found.read); return null;}
      pending.push(...record.children);
      if (record.component.type === "surface" && record.component.kind === "world-3d" && record.component.docSchema === "world-3d@1") {
        if (held || !found.snapshot.hasPreparedScene) {release(found.read); return null;}
        held = found.read; selected = found.snapshot;
      } else release(found.read);
    }
    if (!held || !selected || !live()) return null;
    const read = held, snapshot = selected;
    const pump = async <V>(reader: {advance(credit: typeof grant): V; close(): boolean}, accept: (step: V) => boolean): Promise<void> => {
      try { for (;;) { const step = reader.advance(grant) as V & {kind:string;bytes:number}; spend(step.bytes); if (step.kind === "blocked" || step.kind === "rejected") throw new Error("thumbnail.scene-read"); if (accept(step)) return; if (steps % 64 === 0) await new Promise<void>(resolve => setTimeout(resolve, 0)); } }
      finally {if (!reader.close()) throw new Error("thumbnail.scene-close");}
    };
    const readRecord = async (at: number): Promise<RecordV1 | null> => {
      if (!Number.isSafeInteger(at) || at < 0 || !live()) return null;
      const reader = source.openSceneRecord(read, snapshot, at); if (!reader) return null;
      let value: RecordV1 | null = null;
      await pump(reader, step => {if (step.kind === "value") value = step.value; return step.kind === "complete";});
      return value;
    };
    const readText = async (at: number): Promise<string | null> => {
      if (!Number.isSafeInteger(at) || at < 0 || !live()) return null;
      const reader = source.openSceneText(read, snapshot, at); if (!reader) return null;
      let text = "", found = false;
      await pump(reader, step => {if (step.kind === "text") {found = true; text += step.value; if (text.length > limits.text) throw new Error("thumbnail.scene-text-budget");} return step.kind === "complete";});
      return found ? text : null;
    };
    const readInlineScene = async (): Promise<Record<string, unknown> | null> => {
      if (!live() || read.snapshot !== snapshot) return null;
      const node = snapshot.record, component = node?.component;
      if (!node || component?.type !== "surface") return null;
      const input = component.doc.bytes;
      if (!Number.isSafeInteger(input.length) || input.length < 0 || input.length > limits.packetBytes) return null;
      const packet = new Uint8Array(input.length); for (let index = 0; index < packet.length; index++) packet[index] = input.byteAt(index);
      spend(packet.length);
      let spine: Record<string, unknown>;
      try {const decoded = decodeScenePackValue(packet); if (!decoded || typeof decoded !== "object" || Array.isArray(decoded)) return null; spine = decoded as Record<string, unknown>;} catch {return null;}
      if (!Array.isArray(spine.lanes) || spine.lanes.length > WORLD3D_SCENE_LANES.length) return null;
      const declared = new Map<string, {bytes:number;hash:string}>();
      for (const candidate of spine.lanes) {
        if (!candidate || typeof candidate !== "object") return null;
        const {lane,bytes: extent,hash} = candidate as Record<string, unknown>;
        if (typeof lane !== "string" || !WORLD3D_SCENE_LANES.some(item => item.lane === lane && !item.overlay) || declared.has(lane) || !Number.isSafeInteger(extent) || (extent as number) < 0 || (extent as number) > limits.text || typeof hash !== "string" || !/^[0-9a-f]{16}$/.test(hash)) return null;
        declared.set(lane, {bytes: extent as number,hash});
      }
      if (!declared.has("meshes") || !declared.has("instances")) return null;
      const texts = new Map<string,string>(), encountered = new Set<number>(); let textBytes = 0;
      for (const childId of node.children) {
        if (encountered.has(childId)) return null;
        const carrier = await readNode(childId); if (!carrier) return null;
        const root = carrier.snapshot.record;
        if (!root || root.id !== childId) {release(carrier.read); return null;}
        const lane = WORLD3D_SCENE_LANES.find(item => item.bodyKey === root.key);
        if (!lane || texts.has(lane.bodyKey)) {release(carrier.read); return null;}
        const pending = [...root.children].reverse(); encountered.add(childId); release(carrier.read);
        const chunks: string[] = [];
        while (pending.length) {
          if (encountered.size >= limits.nodes) return null;
          const id = pending.pop()!; if (encountered.has(id)) return null; encountered.add(id);
          const page = await readNode(id); if (!page) return null;
          try {
            const record = page.snapshot.record;
            if (!record || record.id !== id || pending.length + record.children.length + encountered.size > limits.nodes) return null;
            if (record.component.type === "text") {
              const text = packedTextLeaf(record.component.value,record.component.dataAttributes), length = new TextEncoder().encode(text).length;
              textBytes += length; if (textBytes > limits.text) return null; spend(length); chunks.push(text);
            } else if (record.component.type !== "container") return null;
            for (let index = record.children.length - 1; index >= 0; index--) pending.push(record.children[index]!);
          } finally {release(page.read);}
          if (encountered.size % 32 === 0) await new Promise<void>(resolve => setTimeout(resolve, 0));
        }
        const text = chunks.join("");
        if (lane.overlay) {const overlay = sceneOverlayLaneText(text); if (overlay === undefined) return null; texts.set(lane.bodyKey,overlay);}
        else {const reference = declared.get(lane.lane); if (!reference || new TextEncoder().encode(text).length !== reference.bytes || windowResourceTextDigest([text]) !== reference.hash) return null; texts.set(lane.bodyKey,text);}
      }
      for (const [name] of declared) {const lane = WORLD3D_SCENE_LANES.find(item => item.lane === name); if (!lane || !texts.has(lane.bodyKey)) return null;}
      for (const lane of WORLD3D_SCENE_LANES) if (lane.encoding === "json" && texts.has(lane.bodyKey)) {try {JSON.parse(texts.get(lane.bodyKey)!);} catch {return null;}}
      const assembled = sceneFromLanes(spine,texts,WORLD3D_SCENE_LANES.map(lane => ({...lane,field:String(lane.field)}))) as Record<string,unknown>;
      try {const meshes = JSON.parse(String(assembled.meshesJson)); if (!Array.isArray(meshes) || meshes.some(mesh => mesh && typeof mesh === "object" && typeof mesh.content === "string")) return null;} catch {return null;}
      return live() && read.snapshot === snapshot ? assembled : null;
    };
    const scene = await readRecord(0);
    const snapshotFields = scene?.fields.filter(field => field.name === "snapshot") ?? [];
    if (!scene || scene.schema !== "World3dScene" || snapshotFields.length !== 1 || snapshotFields[0]!.source !== null) return null;
    const result = await use({schema:scene.schema,fields:scene.fields,readRecord,readText,readInlineScene});
    return live() && source.view.revision === revision && read.snapshot === snapshot ? result : null;
  } finally {if (held) release(held);}
}

/** 🧊️ Keeps the saved archive, exact window lease and bounded scene within one detached owner. */
export async function withSavedWorldSceneV1<T>(request: Parameters<typeof withSavedWindowSurfaceV1>[0], window: Parameters<typeof withSavedWindowSurfaceV1>[1], use: (view: WorldViewV1) => Promise<T>): Promise<T | null> {
  return withSavedWindowSurfaceV1(request, window, lease => withDetachedWorldSceneV1(lease, request.signal, use));
}

/** 🪶️ Requests the authored no-resource world and lends its complete inline scene to the renderer. */
export async function withSavedInlineWorldSceneV1<T>(request: Parameters<typeof withSavedWindowSurfaceV1>[0], window: Parameters<typeof withSavedWindowSurfaceV1>[1], use: (scene: Record<string, unknown>) => Promise<T>): Promise<T | null> {
  const target = {key:window.window.key,bodyKey:window.window.bodyKey};
  return withSavedWorldSceneV1(request, {viewState:{...window.viewState,treeWindows:[]},window:target}, async view => {
    const scene = await view.readInlineScene();
    return scene === null ? null : use(scene);
  });
}
