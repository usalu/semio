import { SemioFaultError, type AppDefinition } from "@semio-tech/framework";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import type { BrowserSavedHeadV1, BrowserStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { drawnPictureV1 } from "../../../🖼️IconRenderHost/🖨️drawn-picture/🟦️.ts";
import { paintPictureV1 } from "../🎨️paint/🟦️.ts";
import { createThumbnailKeeperV1, guardedPictureV1, pictureOutputV1, thumbnailV1, THUMBNAIL_POLICY_V1, type PicturePainterV1 } from "../🟦️.ts";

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

type Open = Readonly<{ id: string; handle: PluginWasmHandle; port: string; instanceId: number; app: AppDefinition }>;
/** 🖼️ Schedules previews only for the document visible in the owning shell. A document that is left keeps the picture it
 * had already drawn, which the keeper's settled turn may not have reached yet. */
export function createDocumentPictureTrackerV1(documentLibraryViewV1: { snapshot(): Readonly<{ activeId: string | null; failure?: unknown; unsaved?: boolean }>; captureRevision(handle: PluginWasmHandle, app: AppDefinition, instanceId: number, key: string): Promise<() => boolean> }, openStore: () => Promise<BrowserStoreV1>, paint: PicturePainterV1 = paintPictureV1) {
  let open: Open | null = null;
  let started: Promise<Readonly<{ keeper: ReturnType<typeof createThumbnailKeeperV1>; begin(id: string): Promise<void>; leave(id: string, drawn: Uint8Array): Promise<void> }>> | null = null;

  const start = () => started ??= (async () => {
    const store = await openStore();
    let authority: Readonly<{ shown: Open; head: BrowserSavedHeadV1; current: () => boolean }> | null = null;
    const keeper = createThumbnailKeeperV1({
      async picture(id, signal, revision) {
        authority = null;
        const view = documentLibraryViewV1.snapshot(), shown = open;
        if (shown?.id !== id || view.activeId !== id || view.failure) return null;
        if (view.unsaved) return "later";
        const saved = await store.savedSnapshot(id);
        if (signal.aborted || saved === null || saved.head.revision !== revision || open !== shown) return null;
        const revisionCurrent = await documentLibraryViewV1.captureRevision(shown.handle, shown.app, shown.instanceId, id);
        const current = () => { const view = documentLibraryViewV1.snapshot(); return open === shown && view.activeId === id && !view.failure && !view.unsaved && revisionCurrent(); };
        const drawn = drawnPictureV1(String(shown.instanceId));
        if (drawn === "later") return "later";
        const source = await guardedPictureV1(current, async () => drawn ?? (await shown.handle.exportAppMedia!(shown.instanceId, shown.port).catch(unpictured))?.data ?? null, signal);
        const after = documentLibraryViewV1.snapshot();
        if (signal.aborted || open !== shown || after.activeId !== id || after.failure || after.unsaved || !current()) return null;
        authority = { shown, head: saved.head, current };
        return source;
      },
      paint,
      keep: (id, thumbnail) => {
        const view = documentLibraryViewV1.snapshot(), captured = authority;
        if (captured === null || open !== captured.shown || view.activeId !== id || view.failure || view.unsaved || !captured.current()) return Promise.resolve(false);
        return store.setThumbnailForHead(id, captured.head, thumbnail);
      },
      schedule: whenIdle,
      report: (error) => console.warn("[os-shell] no thumbnail of the document", error),
    });
    store.subscribe((change) => { if (change.revision !== null && change.id === open?.id) keeper.saved(change.id, change.revision); });
    const leave = async (id: string, drawn: Uint8Array): Promise<void> => {
      const saved = await store.savedSnapshot(id);
      const thumbnail = saved === null ? null : await thumbnailV1(drawn, paint, new AbortController().signal);
      if (thumbnail !== null) await store.setThumbnailForHead(id, saved!.head, thumbnail);
    };
    return { keeper, leave, begin: async (id: string) => { const saved = await store.savedSnapshot(id); if (open?.id === id && saved !== null) keeper.saved(id, saved.head.revision); } };
  })();

  /** 👀️ Names the program that shows the kept document `id`, so its saves give the library a picture. An app without a picture export gives none. */
  function trackDocumentPictureV1(id: string, document: Pick<Open, "handle" | "app" | "instanceId"> | null): void {
    const port = document?.handle.exportAppMedia ? pictureOutputV1(document.app)?.port : undefined;
    const left = open, drawn = left && left.id !== id ? drawnPictureV1(String(left.instanceId)) : null;
    open = document && port ? { id, handle: document.handle, app: document.app, instanceId: document.instanceId, port } : null;
    if (drawn !== null && drawn !== "later") void started?.then(({ leave }) => leave(left!.id, drawn)).catch((error: unknown) => console.warn("[os-shell] no thumbnail of the document that was left", error));
    if (!open && !started) return;
    void start().then(({ keeper, begin }) => { if (open === null) keeper.cancel(); else if (open.id === id) void begin(id).catch((error: unknown) => console.warn("[os-shell] thumbnail head is unavailable", error)); }, (error: unknown) => { started = null; console.warn("[os-shell] thumbnails are unavailable", error); });
  }
  return trackDocumentPictureV1;
}
