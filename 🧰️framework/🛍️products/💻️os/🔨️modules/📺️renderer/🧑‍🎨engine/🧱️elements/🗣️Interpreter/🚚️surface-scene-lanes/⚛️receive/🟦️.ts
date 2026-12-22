import { useContext, useEffect, useRef, useState } from "../../../⚛️react-port/🟦️.ts";
import { type SceneLane, type SceneLaneRef, type UiNodeRecord } from "@semio-tech/framework";
import { WINDOW_RESOURCE, windowResourceTextDigest, type WindowResourcePage } from "@semio-tech/ui-contract/window-resource";
import { type UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { GuestDocumentWindowContext } from "../../🧭️local-document-owner/🟦️.ts";
import { useTreeWindowContext } from "../../🪟️tree-windows/🟦️.ts";
import { retainedTextBody, surfaceSceneLaneText, utf8ByteLength } from "../🟦️.ts";
import { SceneContentStore, sceneContentText } from "../🧊️content/🟦️.ts";
import { findSceneLaneResources, SceneLaneResourceReader, type SceneResourceLane } from "../📥️resources/🟦️.ts";

type CollectedLane = Readonly<{ hash: string; identity: string; text?: string }>;
type Cursor = { identity: string; bodyKey: string; ref: SceneLaneRef; reader: SceneLaneResourceReader; requested?: WindowResourcePage; clear?: () => void };

function laneIdentity(lane: SceneResourceLane): string {
  return `${lane.bodyKey}:${lane.ref.hash}:${lane.segments.map(({ page }) => page.resource.key).join(",")}`;
}

function verifiedInlineLane(record: UiNodeRecord, store: UiDocumentStore, cursor: Cursor): boolean {
  const { nodes } = store.getState();
  const body = record.children?.map(id => nodes.get(id)).find(node => node?.key === cursor.bodyKey);
  if (!body || body.children?.some(id => nodes.get(id)?.key.startsWith(WINDOW_RESOURCE.prefix))) return false;
  const text = retainedTextBody(id => nodes.get(id), record, cursor.bodyKey, cursor.ref.bytes);
  return text !== undefined && windowResourceTextDigest([text]) === cursor.ref.hash;
}

/** 🚚️ Receives one addressed scene page at a time and releases its window request when the owner changes. */
export function useSceneResourceTexts(record: UiNodeRecord, store: UiDocumentStore, declared: readonly SceneLaneRef[], lanes: readonly SceneLane<Record<string, unknown>>[]) {
  const windowId = useContext(GuestDocumentWindowContext);
  const setFormPage = useTreeWindowContext()?.setFormPage;
  const cursor = useRef<Cursor | undefined>(undefined);
  const owner = useRef({ store, windowId, key: record.key });
  const [collected, setCollected] = useState<ReadonlyMap<string, CollectedLane>>(() => new Map());
  const [received, setReceived] = useState({ identity: "", bytes: 0 });
  const plans = windowId && setFormPage ? findSceneLaneResources(record, store.getState(), declared, lanes, windowId) : [];
  const plan = plans.find(plan => {
    const entry = collected.get(plan.bodyKey);
    return entry?.hash !== plan.ref.hash || entry.identity !== laneIdentity(plan);
  });
  const identity = plan ? laneIdentity(plan) : undefined;

  useEffect(() => {
    if (owner.current.store !== store || owner.current.windowId !== windowId || owner.current.key !== record.key) {
      owner.current = { store, windowId, key: record.key };
      setCollected(new Map());
      setReceived({ identity: "", bytes: 0 });
      return;
    }
    const state = store.getState();
    const stale = [...collected].filter(([bodyKey, entry]) => {
      const lane = lanes.find(lane => lane.bodyKey === bodyKey);
      const ref = lane && declared.find(ref => ref.lane === lane.lane);
      if (!ref || ref.hash !== entry.hash) return true;
      const current = plans.find(plan => plan.bodyKey === bodyKey);
      if (current) return laneIdentity(current) !== entry.identity;
      const root = record.children?.map(id => state.nodes.get(id)).find(node => node?.key === bodyKey);
      if (!root || !root.children?.every(id => state.nodes.has(id))) return false;
      return !root.children.some(id => state.nodes.get(id)?.key.startsWith(WINDOW_RESOURCE.prefix));
    });
    if (stale.length) setCollected(previous => {
      const next = new Map(previous);
      for (const [bodyKey, entry] of stale) if (next.get(bodyKey) === entry) next.delete(bodyKey);
      return next;
    });
    if (!plan && received.identity) setReceived({ identity: "", bytes: 0 });
  });

  useEffect(() => () => {
    const active = cursor.current;
    cursor.current = undefined;
    active?.clear?.();
  }, [store, windowId, record.key]);

  useEffect(() => {
    let active = cursor.current;
    const retained = active;
    if (retained && windowId && setFormPage && !plans.some(plan => plan.bodyKey === retained.bodyKey)
      && declared.some(ref => ref.lane === retained.ref.lane && ref.hash === retained.ref.hash)
      && !verifiedInlineLane(record, store, retained)) return;
    if (active?.identity !== identity) {
      active?.clear?.();
      active = plan && identity ? { identity, bodyKey: plan.bodyKey, ref: plan.ref, reader: new SceneLaneResourceReader(plan) } : undefined;
      cursor.current = active;
    }
    if (!active || !plan) return;
    const current = active.reader.request;
    const segment = current && plan.segments.find(({ page }) => page.resource.key === current.resource.key && page.index === current.index);
    if (current && segment?.carrier.children?.length) {
      const text = surfaceSceneLaneText(store.getState(), segment.carrier);
      const extent = Math.min(current.index * WINDOW_RESOURCE.pageBytes, current.resource.bytes) - active.reader.completedBytes;
      if (utf8ByteLength(text) >= extent - (current.index === current.resource.pages ? 0 : 3)) {
        const accepted = active.reader.accept(segment.page, text);
        const next = active.reader.request;
        if (!accepted || !next) {
          active.clear?.();
          cursor.current = undefined;
          const text = accepted ? active.reader.text : undefined;
          if (text === undefined) console.error("Retained scene resource failed its content check", record.key, plan.ref.lane);
          const identity = active.identity;
          setCollected(previous => new Map(previous).set(plan.bodyKey, { hash: plan.ref.hash, identity, text }));
          return;
        }
        const index = plan.segments.findIndex(({ page }) => page.resource.key === next.resource.key);
        const bytes = plan.segments.slice(0, index).reduce((total, { page }) => total + page.resource.bytes, active.reader.completedBytes);
        setReceived({ identity: active.identity, bytes });
      }
    }
    const next = active.reader.request;
    const prior = active.requested;
    if (!next || prior?.resource.key === next.resource.key && prior.index === next.index) return;
    if (prior && prior.resource.key !== next.resource.key) active.clear?.();
    active.requested = next;
    active.clear = () => setFormPage?.(next.resource.key, 0);
    setFormPage?.(next.resource.key, next.index);
  });

  const texts = new Map<string, string>();
  for (const lane of lanes) {
    const entry = collected.get(lane.bodyKey);
    const plan = plans.find(plan => plan.bodyKey === lane.bodyKey);
    if (plan && entry?.text !== undefined && entry.hash === plan.ref.hash && entry.identity === laneIdentity(plan)) texts.set(lane.bodyKey, entry.text);
  }
  const progress = plan ? { received: received.identity === identity ? received.bytes : 0, total: plan.ref.bytes } : undefined;
  const failed = plans.some(plan => {
    const entry = collected.get(plan.bodyKey);
    return entry?.text === undefined && entry?.identity === laneIdentity(plan);
  });
  const state = store.getState();
  const incompleteMarkers = record.children?.some(id => {
    const root = state.nodes.get(id);
    return root?.children?.some(id => state.nodes.get(id)?.key.startsWith(WINDOW_RESOURCE.prefix))
      && !plans.some(plan => plan.bodyKey === root.key);
  }) ?? false;
  return { texts, progress, failed, incompleteMarkers };
}

/** 🧊️ Receives the content the newest scene names and this surface lacks: it asks for one batch at a time, withdraws what arrived or what a newer scene no longer names, and keeps the rest. `references` is `undefined` while the newest scene's lanes are still arriving, which leaves the open requests alone. */
export function useSceneContent(record: UiNodeRecord, store: UiDocumentStore, references: readonly string[] | undefined) {
  const windowId = useContext(GuestDocumentWindowContext);
  const setFormPage = useTreeWindowContext()?.setFormPage;
  const owner = useRef<{ store: UiDocumentStore; windowId: string; key: string; content: SceneContentStore } | undefined>(undefined);
  if (!windowId) owner.current = undefined;
  else if (owner.current?.store !== store || owner.current.windowId !== windowId || owner.current.key !== record.key) owner.current = { store, windowId, key: record.key, content: new SceneContentStore(windowId, record.key) };
  const content = owner.current?.content;
  if (content && references) {
    content.want(references);
    content.accept(sceneContentText(store.getState(), record) ?? "");
  }
  const complete = references !== undefined && (references.length === 0 || (content?.holds(references) ?? false));
  const issued = useRef(new Map<string, number>());

  useEffect(() => {
    if (!content || !setFormPage || !references) return;
    const wanted = new Map(complete ? [] : content.batch().map(({ key, page }) => [key, page]));
    for (const key of [...issued.current.keys()].reverse()) {
      if (wanted.has(key)) continue;
      issued.current.delete(key);
      setFormPage(key, 0);
    }
    for (const [key, page] of wanted) {
      if (issued.current.get(key) === page) continue;
      issued.current.set(key, page);
      setFormPage(key, page);
    }
  });

  useEffect(() => () => {
    for (const key of [...issued.current.keys()].reverse()) setFormPage?.(key, 0);
    issued.current.clear();
  }, [store, windowId, record.key]);

  const waiting = !complete && references !== undefined && (content?.batch().length ?? 0) > 0;
  return { content, complete, progress: waiting ? content!.progress() : undefined };
}
