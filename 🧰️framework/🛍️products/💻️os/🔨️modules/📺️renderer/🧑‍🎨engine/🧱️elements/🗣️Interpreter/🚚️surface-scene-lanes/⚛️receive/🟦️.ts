import { useContext, useEffect, useRef, useState, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { type SceneLane, type SceneLaneRef, type UiNodeRecord } from "@semio-tech/framework";
import { WINDOW_RESOURCE, windowResourceAttemptKey, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { type UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { GuestDocumentWindowContext } from "../../🧭️local-document-owner/🟦️.ts";
import { useTreeWindowContext } from "../../🪟️tree-windows/🟦️.ts";
import { inspectScenePage, retainedTextBody } from "../🟦️.ts";
import { SceneContentStore, sceneContentKeys, sceneContentText } from "../🧊️content/🟦️.ts";
import { SCENE_IMAGE_CLAIM_MILLISECONDS, SCENE_IMAGE_STALL_MILLISECONDS, sceneImageCache } from "../🗃️images/🟦️.ts";
import { findSceneLaneResources, SceneLaneResourceReader, type SceneResourceLane } from "../📥️resources/🟦️.ts";

type CollectedLane = Readonly<{ hash: string; identity: string; generation: number; text?: string }>;
let nextSceneAttempt = 0;
const SCENE_LANE_STALL_MILLISECONDS = 5000;
type Cursor = {
  generation: number;
  identity: string;
  bodyKey: string;
  ref: SceneLaneRef;
  reader: SceneLaneResourceReader;
  asked: Map<string, number>;
  stalled: boolean;
  stallTimer?: ReturnType<typeof setTimeout>;
};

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
  const liveOwner = useRef({ store, windowId, key: record.key });
  liveOwner.current = { store, windowId, key: record.key };
  const segments = useRef(new Map<string, Map<string, string>>());
  const attempts = useRef(new Map<string, { identity: string; generation: number }>());
  const cancelled = useRef(new Map<string, { identity: string; hash: string }>());
  const [, setCancellationRevision] = useState(0);
  const [collected, setCollected] = useState<ReadonlyMap<string, CollectedLane>>(() => new Map());
  const [, setProgressRevision] = useState(0);
  const plans = windowId && setFormPage ? findSceneLaneResources(record, store.getState(), declared, lanes, windowId) : [];
  const sameOwner = owner.current.store === store && owner.current.windowId === windowId && owner.current.key === record.key;
  const cancelledBodyKeys = new Set((sameOwner ? [...cancelled.current] : []).filter(([bodyKey, entry]) => {
    const lane = lanes.find(lane => lane.bodyKey === bodyKey);
    const ref = lane && declared.find(ref => ref.lane === lane.lane);
    const plan = plans.find(plan => plan.bodyKey === bodyKey);
    return ref?.hash === entry.hash && (!plan || laneIdentity(plan) === entry.identity);
  }).map(([bodyKey]) => bodyKey));
  const missing = plans.filter(plan => {
    if (cancelledBodyKeys.has(plan.bodyKey)) return false;
    const entry = collected.get(plan.bodyKey);
    return entry?.hash !== plan.ref.hash || entry.identity !== laneIdentity(plan);
  });
  const withdraw = (cursor: Cursor) => {
    clearTimeout(cursor.stallTimer);
    cursor.stallTimer = undefined;
    cursor.stalled = false;
    for (const key of cursor.asked.keys()) setFormPage?.(key, 0);
    cursor.asked.clear();
  };
  const armStallTimer = (cursor: Cursor) => {
    clearTimeout(cursor.stallTimer);
    cursor.stalled = false;
    cursor.stallTimer = setTimeout(() => {
      cursor.stallTimer = undefined;
      if (cursors.current.get(cursor.bodyKey) !== cursor || !cursor.asked.size) return;
      cursor.stalled = true;
      setProgressRevision(revision => revision + 1);
    }, SCENE_LANE_STALL_MILLISECONDS);
  };

  useEffect(() => {
    if (owner.current.store !== store || owner.current.windowId !== windowId || owner.current.key !== record.key) {
      owner.current = { store, windowId, key: record.key };
      segments.current.clear();
      attempts.current.clear();
      cancelled.current.clear();
      setCollected(new Map());
      return;
    }
    const state = store.getState();
    for (const [bodyKey, attempt] of attempts.current) {
      const lane = lanes.find(lane => lane.bodyKey === bodyKey);
      const ref = lane && declared.find(ref => ref.lane === lane.lane);
      const plan = plans.find(plan => plan.bodyKey === bodyKey);
      const root = record.children?.map(id => state.nodes.get(id)).find(node => node?.key === bodyKey);
      const inline = !plan && ref && root && !root.children?.some(id => state.nodes.get(id)?.key.startsWith(WINDOW_RESOURCE.prefix)) ? retainedTextBody(id => state.nodes.get(id), record, bodyKey, ref.bytes) : undefined;
      if (!ref || !attempt.identity.startsWith(bodyKey + ":" + ref.hash + ":") || (plan && laneIdentity(plan) !== attempt.identity) || (inline !== undefined && windowResourceTextDigest([inline]) === ref.hash)) attempts.current.delete(bodyKey);
    }
    for (const [bodyKey, entry] of cancelled.current) if (!cancelledBodyKeys.has(bodyKey)) cancelled.current.delete(bodyKey);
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
      if (plan && laneIdentity(plan) === cursor.identity && (attempts.current.get(bodyKey)?.generation ?? 0) === cursor.generation) continue;
      const arriving = windowId && setFormPage && !plans.some(plan => plan.bodyKey === bodyKey)
        && declared.some(ref => ref.lane === cursor.ref.lane && ref.hash === cursor.ref.hash)
        && !verifiedInlineLane(record, store, cursor);
      if (arriving && !cancelledBodyKeys.has(bodyKey)) continue;
      withdraw(cursor);
      cursors.current.delete(bodyKey);
    }
    let received = false;
    for (const plan of missing) {
      let cursor = cursors.current.get(plan.bodyKey);
      if (!cursor) {
        const held = segments.current.get(plan.bodyKey) ?? new Map<string, string>();
        segments.current.set(plan.bodyKey, held);
        const attempt = attempts.current.get(plan.bodyKey);
        const generation = attempt?.identity === laneIdentity(plan) ? attempt.generation : 0;
        cursor = { generation, identity: laneIdentity(plan), bodyKey: plan.bodyKey, ref: plan.ref, reader: new SceneLaneResourceReader(plan, held), asked: new Map(), stalled: false };
        cursors.current.set(plan.bodyKey, cursor);
      }
      const { reader, asked, identity } = cursor;
      let refused = false;
      let advanced = false;
      for (const segment of plan.segments) {
        if (!segment.carrier.children?.length || segment.generation !== cursor.generation || !reader.wants(segment.page)) continue;
        const { text, sealed } = inspectScenePage(store.getState(), segment.carrier);
        if (!sealed) continue;
        if (reader.accept(segment.page, text)) advanced = true;
        else refused = true;
      }
      received ||= advanced;
      const requests = reader.requests;
      if (refused || requests.length === 0) {
        withdraw(cursor);
        cursors.current.delete(plan.bodyKey);
        const complete = refused ? undefined : reader.text;
        if (complete === undefined) console.error("Retained scene resource failed its content check", record.key, plan.ref.lane);
        setCollected(previous => new Map(previous).set(plan.bodyKey, { hash: plan.ref.hash, identity, generation: cursor.generation, text: complete }));
        continue;
      }
      const next = new Map(requests.map(page => [windowResourceAttemptKey(page.resource, cursor.generation), page.index] as const));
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
      if (advanced || (!cursor.stalled && cursor.stallTimer === undefined)) armStallTimer(cursor);
    }
    if (received) setProgressRevision(revision => revision + 1);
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
  const stalledAttempts = sameOwner ? missing.flatMap(plan => {
    const cursor = cursors.current.get(plan.bodyKey);
    return cursor?.stalled && cursor.identity === laneIdentity(plan) ? [{ cursor, generation: cursor.generation }] : [];
  }) : [];
  const stalled = stalledAttempts.length > 0;
  const retry = () => {
    if (liveOwner.current.store !== store || liveOwner.current.windowId !== windowId || liveOwner.current.key !== record.key || nextSceneAttempt >= WINDOW_RESOURCE.maximumGeneration) return;
    const failures = plans.filter(plan => {
      const entry = collected.get(plan.bodyKey);
      return entry?.text === undefined && entry?.identity === laneIdentity(plan) && entry.generation === (attempts.current.get(plan.bodyKey)?.generation ?? 0);
    });
    const resuming = stalledAttempts.filter(({ cursor, generation }) =>
      cursor.stalled && cursor.generation === generation && cursors.current.get(cursor.bodyKey) === cursor);
    if (!failures.length && !resuming.length) return;
    const generation = ++nextSceneAttempt;
    for (const { cursor } of resuming) {
      withdraw(cursor);
      cursor.generation = generation;
      attempts.current.set(cursor.bodyKey, { identity: cursor.identity, generation });
    }
    if (resuming.length) setProgressRevision(revision => revision + 1);
    for (const plan of failures) attempts.current.set(plan.bodyKey, { identity: laneIdentity(plan), generation });
    if (failures.length) setCollected(previous => {
      const next = new Map(previous);
      for (const plan of failures) if (next.get(plan.bodyKey) === collected.get(plan.bodyKey)) next.delete(plan.bodyKey);
      return next;
    });
  };
  const missingGenerations = new Map(missing.map(plan => [plan.bodyKey, attempts.current.get(plan.bodyKey)?.generation ?? 0] as const));
  const cancel = () => {
    if (liveOwner.current.store !== store || liveOwner.current.windowId !== windowId || liveOwner.current.key !== record.key) return;
    let changed = false;
    for (const plan of missing) {
      const identity = laneIdentity(plan);
      if (cancelled.current.has(plan.bodyKey) || (attempts.current.get(plan.bodyKey)?.generation ?? 0) !== missingGenerations.get(plan.bodyKey)) continue;
      changed = true;
      const cursor = cursors.current.get(plan.bodyKey);
      if (cursor && cursor.identity === identity) { withdraw(cursor); cursors.current.delete(plan.bodyKey); }
      cancelled.current.set(plan.bodyKey, { identity, hash: plan.ref.hash });
    }
    if (changed) setCancellationRevision(value => value + 1);
  };
  const restart = () => {
    if (liveOwner.current.store !== store || liveOwner.current.windowId !== windowId || liveOwner.current.key !== record.key || nextSceneAttempt >= WINDOW_RESOURCE.maximumGeneration || !cancelledBodyKeys.size) return;
    const active = [...cancelledBodyKeys].filter(bodyKey => cancelled.current.has(bodyKey));
    if (!active.length) return;
    const generation = ++nextSceneAttempt;
    for (const bodyKey of active) {
      const entry = cancelled.current.get(bodyKey);
      if (!entry) continue;
      attempts.current.set(bodyKey, { identity: entry.identity, generation });
      cancelled.current.delete(bodyKey);
    }
    setCancellationRevision(value => value + 1);
  };
  return { texts, progress, failed, stalled, incompleteMarkers, retry, canRetry: (failed || stalled) && nextSceneAttempt < WINDOW_RESOURCE.maximumGeneration, cancel, canCancel: missing.length > 0, cancelledBodyKeys, restart, canRestart: cancelledBodyKeys.size > 0 && nextSceneAttempt < WINDOW_RESOURCE.maximumGeneration };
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
