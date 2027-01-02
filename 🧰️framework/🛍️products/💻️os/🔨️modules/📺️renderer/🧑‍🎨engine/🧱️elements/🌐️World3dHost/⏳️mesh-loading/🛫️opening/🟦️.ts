/** 🛫️ Starts a World's mesh transfers before its canvas exists. A canvas is sized by a resize observation and drawn on an
 * animation frame, and a page that paints nothing (background tab, hidden or starved view) receives neither, so work owned
 * by the scene tree alone would wait for the first frame.
 *
 * 🧱️ Child module of {@link ../🟦️.ts | mesh-loading}.
 */
import { useCallback, useLayoutEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import type { WorldMeshLoading } from "../🟦️.ts";

export type WorldMeshOpeningSource = { readonly ready: Promise<unknown>; readonly release: () => void };

/** 🗒️ The mesh sources the placed instances will ask for, each once. */
export function worldOpeningMeshUrlsV1(
  instances: readonly { readonly meshId?: string }[],
  meshes: readonly { readonly id: string; readonly url?: string }[],
): readonly string[] {
  const placed = new Set(instances.map((instance) => instance.meshId));
  return [...new Set(meshes.flatMap((mesh) => (mesh.url && placed.has(mesh.id) ? [mesh.url] : [])))];
}

/** 🤝️ Holds and announces the sources until the returned handover says the scene tree has mounted its own consumers. */
export function createWorldMeshOpeningV1(loading: WorldMeshLoading, open: (url: string) => WorldMeshOpeningSource | undefined, resetCache: (url: string) => void = () => {}) {
  type Opening = { readonly endControl: () => void; endAttempt?: () => void };
  const held = new Map<string, Opening>();
  let canvas: object | undefined;
  const closeAttempt = (entry: Opening) => {
    const end = entry.endAttempt;
    entry.endAttempt = undefined;
    end?.();
  };
  const drop = (url: string) => {
    const entry = held.get(url);
    if (!entry) return;
    held.delete(url);
    closeAttempt(entry);
    entry.endControl();
  };
  const mounted = (url: string, entry: Opening) => held.get(url) === entry;
  const observe = (url: string, entry: Opening, source: WorldMeshOpeningSource) => {
    let leave = () => {}, retireAction = () => {};
    let closed = false;
    const settle = () => { leave(); retireAction(); };
    const close = () => {
      if (closed) return;
      closed = true;
      settle();
      source.release();
    };
    entry.endAttempt = close;
    void source.ready.then(settle, () => {
      if (closed || !mounted(url, entry) || entry.endAttempt !== close) return;
      close();
      if (mounted(url, entry)) fail(url, entry);
    });
    leave = loading.enter(url, "pending");
    if (closed) { leave(); return; }
    retireAction = loading.offerAction("cancel", () => {
      if (!mounted(url, entry) || entry.endAttempt !== close) return;
      close();
      if (!mounted(url, entry)) return;
      loading.setSourcePaused(url, true);
      if (mounted(url, entry)) pause(url, entry);
    });
    if (closed) retireAction();
  };
  const pause = (url: string, entry: Opening) => {
    let leave = () => {}, retireAction = () => {};
    const close = () => { leave(); retireAction(); };
    entry.endAttempt = close;
    leave = loading.enter(url, "cancelled");
    if (!mounted(url, entry)) { leave(); return; }
    retireAction = loading.offerAction("resume", () => {
      if (!mounted(url, entry) || entry.endAttempt !== close) return;
      close();
      if (!mounted(url, entry)) return;
      loading.setSourcePaused(url, false);
      if (!mounted(url, entry)) return;
      reopen(url, entry);
    });
  };
  const reopen = (url: string, entry: Opening) => {
    const source = open(url);
    if (source) observe(url, entry, source);
    else drop(url);
  };
  const fail = (url: string, entry: Opening) => {
    let leave = () => {}, retireRetry = () => {};
    const close = () => { leave(); retireRetry(); };
    entry.endAttempt = close;
    leave = loading.enter(url, "failed");
    if (!mounted(url, entry) || entry.endAttempt !== close) { leave(); return; }
    retireRetry = loading.offerRetry(url, {
      resetCache: () => { if (mounted(url, entry) && entry.endAttempt === close) resetCache(url); },
      restart: () => {
        if (!mounted(url, entry) || entry.endAttempt !== close) return;
        close();
        if (mounted(url, entry)) reopen(url, entry);
      },
    });
  };
  const openWanted = () => {
    if (canvas) return;
    for (const [url, entry] of held) {
      if (entry.endAttempt) continue;
      if (loading.sourcePaused(url)) pause(url, entry);
      else reopen(url, entry);
    }
  };
  return {
    want(urls: readonly string[]) {
      const wanted = new Set(urls);
      for (const url of held.keys()) if (!wanted.has(url)) drop(url);
      for (const url of wanted) if (!held.has(url)) held.set(url, { endControl: loading.holdSource(url) });
      openWanted();
    },
    handover() {
      const owner = {};
      canvas = owner;
      for (const entry of held.values()) closeAttempt(entry);
      return () => {
        if (canvas !== owner) return;
        canvas = undefined;
        queueMicrotask(openWanted);
      };
    },
    release() {
      canvas = undefined;
      for (const url of held.keys()) drop(url);
    },
  };
}

/** 🪝️ Returns the handover to mount after the scene's own mesh consumers. */
export function useWorldMeshOpeningV1(urls: readonly string[], loading: WorldMeshLoading, open: (url: string) => WorldMeshOpeningSource | undefined, resetCache: (url: string) => void): () => () => void {
  const opening = useRef<ReturnType<typeof createWorldMeshOpeningV1> | null>(null);
  opening.current ??= createWorldMeshOpeningV1(loading, open, resetCache);
  useLayoutEffect(() => opening.current!.want(urls), [urls]);
  useLayoutEffect(() => () => opening.current!.release(), []);
  return useCallback(() => opening.current!.handover(), []);
}

/** 🏁️ Placed after the mesh consumers of a scene tree: its effect runs once theirs have taken their leases. */
export function WorldMeshOpeningHandoverV1({ onMounted }: { readonly onMounted: () => () => void }): null {
  useLayoutEffect(onMounted, [onMounted]);
  return null;
}
