import { useContext, useEffect, useRef, useState, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { type SceneLane, type SceneLaneRef, type UiNodeRecord } from "@semio-tech/framework";
import { WINDOW_RESOURCE, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { type UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { GuestDocumentWindowContext } from "../../🧭️local-document-owner/🟦️.ts";
import { useTreeWindowContext } from "../../🪟️tree-windows/🟦️.ts";
import { retainedTextBody, surfaceSceneLaneText, utf8ByteLength } from "../🟦️.ts";
import { SceneContentStore, sceneContentKeys, sceneContentText } from "../🧊️content/🟦️.ts";
import { SCENE_IMAGE_CLAIM_MILLISECONDS, SCENE_IMAGE_STALL_MILLISECONDS, sceneImageCache } from "../🗃️images/🟦️.ts";
import { findSceneLaneResources, SceneLaneResourceReader, type SceneResourceLane } from "../📥️resources/🟦️.ts";

type CollectedLane = Readonly<{ hash: string; identity: string; text?: string }>;
type Cursor = { identity: string; bodyKey: string; ref: SceneLaneRef; reader: SceneLaneResourceReader; asked: Map<string, number> };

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

/** 🚚️ Receives the scene pages of every missing lane segment, asking for all of them at once, and withdraws each request when its segment is here or its owner changes. A guest that answers one segment per render is served as well: each arrival changes the requests, which renders the next. */
export function useSceneResourceTexts(record: UiNodeRecord, store: UiDocumentStore, declared: readonly SceneLaneRef[], lanes: readonly SceneLane<Record<string, unknown>>[]) {
  const windowId = useContext(GuestDocumentWindowContext);
  const setFormPage = useTreeWindowContext()?.setFormPage;
  const cursors = useRef(new Map<string, Cursor>());
  const owner = useRef({ store, windowId, key: record.key });
  const segments = useRef(new Map<string, Map<string, string>>());
  const [collected, setCollected] = useState<ReadonlyMap<string, CollectedLane>>(() => new Map());
  const [, setReceived] = useState(0);
  const plans = windowId && setFormPage ? findSceneLaneResources(record, store.getState(), declared, lanes, windowId) : [];
  const missing = plans.filter(plan => {
    const entry = collected.get(plan.bodyKey);
    return entry?.hash !== plan.ref.hash || entry.identity !== laneIdentity(plan);
  });
  const withdraw = (cursor: Cursor) => {
    for (const key of cursor.asked.keys()) setFormPage?.(key, 0);
    cursor.asked.clear();
  };

  useEffect(() => {
    if (owner.current.store !== store || owner.current.windowId !== windowId || owner.current.key !== record.key) {
      owner.current = { store, windowId, key: record.key };
      segments.current.clear();
      setCollected(new Map());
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
  });

  useEffect(() => () => {
    for (const cursor of cursors.current.values()) withdraw(cursor);
    cursors.current.clear();
  }, [store, windowId, record.key]);

  useEffect(() => {
    for (const [bodyKey, cursor] of [...cursors.current]) {
      const plan = missing.find(plan => plan.bodyKey === bodyKey);
      if (plan && laneIdentity(plan) === cursor.identity) continue;
      const arriving = windowId && setFormPage && !plans.some(plan => plan.bodyKey === bodyKey)
        && declared.some(ref => ref.lane === cursor.ref.lane && ref.hash === cursor.ref.hash)
        && !verifiedInlineLane(record, store, cursor);
      if (arriving) continue;
      withdraw(cursor);
      cursors.current.delete(bodyKey);
    }
    for (const plan of missing) {
      let cursor = cursors.current.get(plan.bodyKey);
      if (!cursor) {
        const held = segments.current.get(plan.bodyKey) ?? new Map<string, string>();
        segments.current.set(plan.bodyKey, held);
        cursor = { identity: laneIdentity(plan), bodyKey: plan.bodyKey, ref: plan.ref, reader: new SceneLaneResourceReader(plan, held), asked: new Map() };
        cursors.current.set(plan.bodyKey, cursor);
      }
      const { reader, asked, identity } = cursor;
      let refused = false;
      for (const wanted of reader.requests) {
        const segment = plan.segments.find(({ page }) => page.resource.key === wanted.resource.key && page.index === wanted.index);
        if (!segment?.carrier.children?.length) continue;
        const text = surfaceSceneLaneText(store.getState(), segment.carrier);
        const done = Math.max(0, wanted.index - 1) * WINDOW_RESOURCE.pageBytes;
        const extent = Math.min(wanted.index * WINDOW_RESOURCE.pageBytes, wanted.resource.bytes) - done;
        if (utf8ByteLength(text) < extent - (wanted.index === wanted.resource.pages ? 0 : 3)) continue;
        if (reader.accept(segment.page, text)) setReceived(reader.completedBytes);
        else refused = true;
      }
      if (refused || reader.requests.length === 0) {
        withdraw(cursor);
        cursors.current.delete(plan.bodyKey);
        const complete = refused ? undefined : reader.text;
        if (complete === undefined) console.error("Retained scene resource failed its content check", record.key, plan.ref.lane);
        setCollected(previous => new Map(previous).set(plan.bodyKey, { hash: plan.ref.hash, identity, text: complete }));
        continue;
      }
      const next = new Map(reader.requests.map(page => [page.resource.key, page.index] as const));
      for (const key of [...asked.keys()]) {
        if (next.has(key)) continue;
        asked.delete(key);
        setFormPage?.(key, 0);
      }
      for (const [key, index] of next) {
        if (asked.get(key) === index) continue;
        asked.set(key, index);
        setFormPage?.(key, index);
      }
    }
  });

  const texts = new Map<string, string>();
  for (const lane of lanes) {
    const entry = collected.get(lane.bodyKey);
    const plan = plans.find(plan => plan.bodyKey === lane.bodyKey);
    if (plan && entry?.text !== undefined && entry.hash === plan.ref.hash && entry.identity === laneIdentity(plan)) texts.set(lane.bodyKey, entry.text);
  }
  const progress = missing.length
    ? { received: missing.reduce((sum, plan) => sum + (cursors.current.get(plan.bodyKey)?.identity === laneIdentity(plan) ? cursors.current.get(plan.bodyKey)!.reader.completedBytes : 0), 0), total: missing.reduce((sum, plan) => sum + plan.ref.bytes, 0) }
    : undefined;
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
      if (wanted.has(key) || (!complete && content.awaiting(key))) continue;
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

/** 🪪️ One image a scene names: the key that changes with its pixels and the address it has in this surface's guest. */
export type SceneImageReference = Readonly<{ digest: string; content: string; slot?: string }>;

type ImageOwner = { readonly store: UiDocumentStore; readonly windowId: string; readonly key: string; readonly content: SceneContentStore; readonly holder: object; carrier: string; readonly fetching: Map<string, SceneImageReference>; readonly interim: Map<string, string> };

/** 🖼️ Receives the images the newest scene names and this page lacks into the page's image cache, in the given order, one batch at a time and only those no other surface is asking for. Pages the guest pushed unasked are taken too. `images` is `undefined` while the newest scene's lane is still arriving, which leaves the open requests alone. `cancel` stops asking until `resume` or until the named images change. */
export function useSceneImages(record: UiNodeRecord, store: UiDocumentStore, raster: boolean, images: readonly SceneImageReference[] | undefined, scene: unknown) {
  const windowId = useContext(GuestDocumentWindowContext);
  const setFormPage = useTreeWindowContext()?.setFormPage;
  const owner = useRef<ImageOwner | undefined>(undefined);
  const [retries, setRetry] = useState(0);
  useSyncExternalStore(sceneImageCache.subscribe, sceneImageCache.revision, sceneImageCache.revision);
  if (!windowId || !raster) owner.current = undefined;
  else if (owner.current?.store !== store || owner.current.windowId !== windowId || owner.current.key !== record.key) owner.current = { store, windowId, key: record.key, content: new SceneContentStore(windowId, record.key), holder: {}, carrier: "", fetching: new Map(), interim: new Map() };
  const active = owner.current;
  const interim = new Map<string, string>();
  const fetched = (images ?? []).map((image) => {
    if (!active || image.slot === undefined) return image;
    const previous = active.fetching.get(image.slot);
    const superseded = previous !== undefined && previous.content !== image.content;
    const next = superseded && !sceneImageCache.has(previous.digest) && active.content.started(previous.content) && active.content.pending(previous.content) ? previous : image;
    if (superseded && sceneImageCache.has(previous.digest)) active.interim.set(image.slot, previous.digest);
    if (sceneImageCache.has(image.digest)) active.interim.delete(image.slot);
    const stand = active.interim.get(image.slot);
    if (stand !== undefined) interim.set(image.digest, stand);
    active.fetching.set(image.slot, next);
    return next;
  });
  const digests = new Map([...fetched, ...(images ?? [])].map(({ content, digest }) => [content, digest]));
  const asked = new Set(fetched.map(({ content }) => content));
  const kept = [...new Set([...digests.values(), ...interim.values()])];
  const held = (reference: string) => sceneImageCache.has(digests.get(reference)!);
  if (active) {
    if (images) {
      sceneImageCache.name(active.holder, kept);
      active.content.want([...digests.keys()], scene);
    }
    const carrier = sceneContentText(store.getState(), record) ?? "";
    if (carrier !== active.carrier) sceneImageCache.answered(active.holder);
    active.carrier = carrier;
    active.content.accept(carrier, new Set([...digests.keys()].filter(held).flatMap(sceneContentKeys)));
    for (const [reference, digest] of digests) {
      const data = active.content.contents.get(reference);
      if (typeof data === "string") sceneImageCache.put(digest, data);
    }
    if (images) active.content.retain([]);
  }
  const issued = useRef(new Map<string, number>());
  const named = images && images.map((image) => image.digest).sort().join("\n");
  const previous = useRef<string | undefined>(undefined);

  useEffect(() => {
    if (named === undefined) return;
    if (previous.current !== undefined && previous.current !== named) sceneImageCache.resume([...digests.values()]);
    previous.current = named;
  }, [named]);

  useEffect(() => {
    if (!active || !setFormPage || !images) return;
    sceneImageCache.name(active.holder, kept);
    const admitted = new Set<string>();
    const wanted = new Map(active.content.batch((reference) => {
      const digest = digests.get(reference)!;
      if (!asked.has(reference) || held(reference) || !sceneImageCache.claim(active.holder, digest)) return false;
      admitted.add(digest);
      return true;
    }).map(({ key, page }) => [key, page]));
    sceneImageCache.unclaim(active.holder, admitted);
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
    if (wanted.size > 0 || !missing.some((reference) => !sceneImageCache.cancelled(digests.get(reference)!))) return;
    const timer = setTimeout(() => setRetry((retry) => retry + 1), SCENE_IMAGE_CLAIM_MILLISECONDS);
    return () => clearTimeout(timer);
  });

  useEffect(() => {
    const holder = owner.current?.holder;
    return () => {
      for (const key of [...issued.current.keys()].reverse()) setFormPage?.(key, 0);
      issued.current.clear();
      if (holder) sceneImageCache.forget(holder);
    };
  }, [store, windowId, record.key]);

  const missing = active ? [...digests.keys()].filter((reference) => !held(reference) && active.content.pending(reference)) : [];

  const outstanding = missing.join("\n");
  const heard = active?.carrier;
  useEffect(() => {
    if (!setFormPage || outstanding === "") return;
    const timer = setTimeout(() => {
      if (issued.current.size === 0) return;
      for (const key of [...issued.current.keys()].reverse()) setFormPage(key, 0);
      issued.current.clear();
      setRetry((retry) => retry + 1);
    }, SCENE_IMAGE_STALL_MILLISECONDS);
    return () => clearTimeout(timer);
  }, [outstanding, heard, retries, setFormPage === undefined]);

  return {
    interim,
    progress: missing.length > 0 ? active!.content.progress(held) : undefined,
    cancelled: missing.length > 0 && missing.every((reference) => sceneImageCache.cancelled(digests.get(reference)!)),
    cancel: () => sceneImageCache.cancel(missing.map((reference) => digests.get(reference)!)),
    resume: () => sceneImageCache.resume([...digests.values()]),
  };
}
