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
export function createWorldMeshOpeningV1(loading: WorldMeshLoading, open: (url: string) => WorldMeshOpeningSource | undefined) {
  const held = new Map<string, () => void>();
  let handedOver = false;
  const drop = (url: string) => {
    held.get(url)?.();
    held.delete(url);
  };
  const release = () => [...held.keys()].forEach(drop);
  return {
    want(urls: readonly string[]) {
      if (handedOver) return;
      for (const url of [...held.keys()]) if (!urls.includes(url)) drop(url);
      for (const url of urls) {
        if (held.has(url)) continue;
        const source = open(url);
        if (!source) continue;
        const leave = loading.enter(url, "pending");
        held.set(url, () => {
          leave();
          source.release();
        });
        void source.ready.then(leave, leave);
      }
    },
    handover() {
      handedOver = true;
      release();
    },
    release,
  };
}

/** 🪝️ Returns the handover to mount after the scene's own mesh consumers. */
export function useWorldMeshOpeningV1(urls: readonly string[], loading: WorldMeshLoading, open: (url: string) => WorldMeshOpeningSource | undefined): () => void {
  const opening = useRef<ReturnType<typeof createWorldMeshOpeningV1> | null>(null);
  opening.current ??= createWorldMeshOpeningV1(loading, open);
  const key = JSON.stringify(urls);
  useLayoutEffect(() => opening.current!.want(JSON.parse(key) as string[]), [key]);
  useLayoutEffect(() => () => opening.current!.release(), []);
  return useCallback(() => opening.current!.handover(), []);
}

/** 🏁️ Placed after the mesh consumers of a scene tree: its effect runs once theirs have taken their leases. */
export function WorldMeshOpeningHandoverV1({ onMounted }: { readonly onMounted: () => void }): null {
  useLayoutEffect(onMounted, [onMounted]);
  return null;
}
