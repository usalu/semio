import { SemioFaultError, type AppDefinition } from "@semio-tech/framework";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import type { BrowserSavedHeadV1, BrowserStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { drawnPictureV1 } from "../../../🖼️IconRenderHost/🖨️drawn-picture/🟦️.ts";
import { paintPictureV1 } from "../🎨️paint/🟦️.ts";
import { createThumbnailKeeperV1, guardedPictureV1, pictureOutputV1, thumbnailV1, THUMBNAIL_POLICY_V1, type PictureOutputV1, type PicturePainterV1 } from "../🟦️.ts";
import { savedPictureV1 } from "./saved-picture.ts";

const whenIdle = (run: () => void): (() => void) => {
  let idle: number | undefined;
  const timer = window.setTimeout(() => {
    if (window.requestIdleCallback) idle = window.requestIdleCallback(run, { timeout: THUMBNAIL_POLICY_V1.idleTimeoutMilliseconds });
    else run();
  }, THUMBNAIL_POLICY_V1.settleMilliseconds);
  return () => {
    window.clearTimeout(timer);
    if (idle !== undefined) window.cancelIdleCallback(idle);
  };
};

/** 🙅️ A program that refuses to export its picture has none for this revision: nothing to retry or report. */
const unpictured = (error: unknown): null => {
  if (error instanceof SemioFaultError) return null;
  throw error;
};

type Open = Readonly<{ id: string; handle: PluginWasmHandle; picture: PictureOutputV1; instanceId: number; app: AppDefinition }>;
/** 🖼️ Schedules previews only for the document visible in the owning shell. A document that is left keeps the picture it
 * had verified against its saved revision before leaving. */
export function createDocumentPictureTrackerV1(documentLibraryViewV1: { snapshot(): Readonly<{ activeId: string | null; failure?: unknown; unsaved?: boolean }>; captureRevision(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, key: string): Promise<() => boolean> }, openStore: () => Promise<BrowserStoreV1>, paint: PicturePainterV1 = paintPictureV1) {
  let open: Open | null = null;
  let newestRevision: number | null = null;
  let activeKeeper: ReturnType<typeof createThumbnailKeeperV1> | null = null;
  let proof: Readonly<{ shown: Open; head: BrowserSavedHeadV1; current: () => boolean; source: Uint8Array }> | null = null;
  let started: Promise<Readonly<{ keeper: ReturnType<typeof createThumbnailKeeperV1>; begin(shown: Open): Promise<void>; leave(id: string, head: BrowserSavedHeadV1, source: Uint8Array): Promise<void> }>> | null = null;

  const start = () => started ??= (async () => {
    const store = await openStore();
    const keeper = createThumbnailKeeperV1({
      async picture(id, signal, revision) {
        proof = null;
        const view = documentLibraryViewV1.snapshot(), shown = open;
        if (shown?.id !== id || view.activeId !== id || view.failure) return null;
        if (view.unsaved) return "later";
        const saved = await store.savedSnapshot(id, { unpictured: true });
        if (signal.aborted || saved === null || saved.head.revision !== revision || open !== shown) return null;
        const owns = () => {
          const view = documentLibraryViewV1.snapshot();
          return open === shown && view.activeId === id && !view.failure && !view.unsaved;
        };
        let current = owns;
        let source: Uint8Array | null;
        if (shown.handle.loadAppDocumentArchive) {
          source = await guardedPictureV1(owns, () => savedPictureV1({
            handle: shown.handle, appId: shown.app.id, instanceId: shown.instanceId,
            picture: shown.picture, saved: saved.bytes, signal,
          }).catch(unpictured), signal);
        } else {
          const revisionCurrent = await documentLibraryViewV1.captureRevision(shown.handle, shown.app, shown.instanceId, id);
          current = () => owns() && revisionCurrent();
          if (signal.aborted || !current()) return null;
          const drawn = drawnPictureV1(String(shown.instanceId));
          if (drawn === "later") return "later";
          source = await guardedPictureV1(current, async () => drawn ?? (await shown.handle.exportAppMedia?.(shown.instanceId, shown.picture.port).catch(unpictured))?.data ?? null, signal);
        }
        if (signal.aborted || !current()) return null;
        if (source !== null) proof = { shown, head: saved.head, current, source };
        return source;
      },
      paint,
      keep: async (id, thumbnail) => {
        const view = documentLibraryViewV1.snapshot(), captured = proof;
        if (captured === null || open !== captured.shown || view.activeId !== id || view.failure || view.unsaved || !captured.current()) return false;
        const kept = await store.setThumbnailForHead(id, captured.head, thumbnail);
        if (kept && proof === captured) proof = null;
        return kept;
      },
      schedule: whenIdle,
      report: (error) => console.warn("[os-shell] no thumbnail of the document", error),
    });
    activeKeeper = keeper;
    const queue = (shown: Open, revision: number): void => {
      if (open !== shown || (newestRevision !== null && revision < newestRevision)) return;
      newestRevision = revision;
      keeper.saved(shown.id, revision);
    };
    store.subscribe(change => {
      const shown = open;
      if (shown?.id === change.id && change.revision !== null) queue(shown, change.revision);
    }, {local: true});
    const leave = async (id: string, head: BrowserSavedHeadV1, source: Uint8Array): Promise<void> => {
      const thumbnail = await thumbnailV1(source, paint, new AbortController().signal);
      if (thumbnail !== null) await store.setThumbnailForHead(id, head, thumbnail);
    };
    const begin = async (shown: Open) => {
      const revision = await store.unpicturedRevision(shown.id);
      if (revision !== null) queue(shown, revision);
    };
    return { keeper, leave, begin };
  })();

  /** 👀️ Names the program that shows the kept document `id`, so its saves give the library a picture. An app without a picture export gives none. */
  function trackDocumentPictureV1(id: string, document: Pick<Open, "handle" | "app" | "instanceId"> | null): void {
    const picture = document && (document.handle.loadAppDocumentArchive || document.handle.exportAppMedia) ? pictureOutputV1(document.app) : null;
    const left = open, captured = proof;
    const departure = left && left.id !== id && captured?.shown === left && captured.current() ? captured : null;
    const next = document && picture ? { id, handle: document.handle, app: document.app, instanceId: document.instanceId, picture } : null;
    const same = left !== null && next !== null && left.id === next.id && left.handle === next.handle && left.app === next.app && left.instanceId === next.instanceId && left.picture.port === next.picture.port && left.picture.mediaType === next.picture.mediaType;
    if (!same) {
      activeKeeper?.cancel();
      newestRevision = null;
    }
    open = same ? left : next;
    if (!same) proof = null;
    if (departure !== null) void started?.then(({ leave }) => leave(left!.id, departure.head, departure.source)).catch((error: unknown) => console.warn("[os-shell] no thumbnail of the document that was left", error));
    if (!open && !started) return;
    const shown = open;
    void start().then(({ keeper, begin }) => {
      if (open === null) keeper.cancel();
      else if (open === shown) void begin(shown).catch((error: unknown) => console.warn("[os-shell] thumbnail head is unavailable", error));
    }, (error: unknown) => { started = null; console.warn("[os-shell] thumbnails are unavailable", error); });
  }
  return trackDocumentPictureV1;
}
