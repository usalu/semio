import type { AppDefinition } from "@semio-tech/framework";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import type { BrowserSavedHeadV1, BrowserStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { paintPictureV1 } from "../🎨️paint/🟦️.ts";
import { createThumbnailKeeperV1, guardedPictureV1, pictureOutputV1, THUMBNAIL_POLICY_V1, type PictureOutputV1 } from "../🟦️.ts";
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

type Program = Readonly<{ handle: PluginWasmHandle; instanceId: number; app: AppDefinition }>;
type Open = Program & Readonly<{ id: string; picture: PictureOutputV1 }>;
/** 🖼️ Schedules previews only for the document visible in the owning shell. */
export function createDocumentPictureTrackerV1(
  documentLibraryViewV1: { snapshot(): Readonly<{ activeId: string | null; failure?: unknown }> },
  openStore: () => Promise<Pick<BrowserStoreV1, "savedSnapshot" | "unpicturedRevision" | "setThumbnailForHead" | "subscribe">>,
) {
  let open: Open | null = null;
  let started: Promise<Readonly<{ keeper: ReturnType<typeof createThumbnailKeeperV1>; begin(shown: Open): Promise<void> }>> | null = null;
  const current = (shown: Open) => {
    const view = documentLibraryViewV1.snapshot();
    return open === shown && view.activeId === shown.id && !view.failure;
  };

  const start = () => started ??= (async () => {
    const store = await openStore();
    let authority: Readonly<{ shown: Open; head: BrowserSavedHeadV1 }> | null = null;
    const keeper = createThumbnailKeeperV1({
      async picture(id, signal, revision) {
        authority = null;
        const shown = open;
        if (shown?.id !== id || !current(shown)) return null;
        const saved = await store.savedSnapshot(id, {unpictured: true});
        if (saved === null || saved.head.revision !== revision) return null;
        const source = await guardedPictureV1(() => current(shown), () => savedPictureV1({
          handle: shown.handle, appId: shown.app.id, instanceId: shown.instanceId, picture: shown.picture, saved: saved.bytes, signal,
        }), signal);
        if (source !== null) authority = { shown, head: saved.head };
        return source;
      },
      paint: paintPictureV1,
      keep: (id, thumbnail) => {
        const captured = authority;
        if (captured === null || !current(captured.shown)) return Promise.resolve(false);
        return store.setThumbnailForHead(id, captured.head, thumbnail);
      },
      schedule: whenIdle,
      report: (error) => console.warn("[os-shell] no thumbnail of the document", error),
    });
    store.subscribe((change) => { if (change.revision !== null && change.id === open?.id) keeper.saved(change.id, change.revision); }, {local: true});
    return { keeper, begin: async (shown: Open) => { const revision = await store.unpicturedRevision(shown.id); if (current(shown) && revision !== null) keeper.saved(shown.id, revision); } };
  })();

  /** 👀️ Names the program that shows the kept document `id`, so its saves give the library a picture. An app without a picture export gives none. */
  function trackDocumentPictureV1(id: string, program: Program | null): void {
    const picture = program?.handle.loadAppDocumentArchive ? pictureOutputV1(program.app) : null;
    if (program !== null && open?.id === id && open.handle === program.handle && open.instanceId === program.instanceId && open.app.id === program.app.id) return;
    const shown = open = program === null || picture === null ? null : { ...program, id, picture };
    if (shown === null && started === null) return;
    void start().then(({ keeper, begin }) => {
      if (open !== shown) return;
      keeper.cancel();
      if (shown !== null) void begin(shown).catch((error: unknown) => console.warn("[os-shell] thumbnail head is unavailable", error));
    }, (error: unknown) => { started = null; console.warn("[os-shell] thumbnails are unavailable", error); });
  }
  return trackDocumentPictureV1;
}
