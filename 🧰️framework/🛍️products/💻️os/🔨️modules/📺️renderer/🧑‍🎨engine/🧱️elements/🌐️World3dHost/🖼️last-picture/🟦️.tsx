/** 🖼️ The last picture on screen: read-only 3D windows drawn from the start of the page until the real ones stand, and the keeper that takes the next picture in idle time after a save. */
import { isEditableEventTarget, isEditorControlTarget } from "../../⌨️editor-input/🟦️.ts";
import * as React from "../../⚛️react-port/🟦️.ts";
import { type ComponentSceneHostProps } from "@semio-tech/framework";
import { type BrowserFolderV1, browserDocumentKeyV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { indexedDbDerivedRecordsV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";
import { pluginActorTraps } from "../../🔌️PluginRuntime/🟦️.tsx";
import { documentOpeningV1, OPENING_STALL_MS, recoveryRepeatsV1, type DocumentOpeningV1 } from "../../🏛️ShellHost/🛟️browser-recovery/🟦️.ts";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { WindowInstanceIdContext } from "../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { World3dHost } from "../🟦️.tsx";
import { World3dCameraSyncContext } from "../🪟️window-view-store/🟦️.tsx";
import { KeptViewDocumentContext } from "../../💾️kept-view/🟦️.ts";
import { handWorld3dCameraV1, world3dPicturedV1, World3dPictureContext, world3dShownV1 } from "./🪞️shown/🟦️.ts";
import {
  forgetLastPictureV1,
  lastPictureDigestV1,
  lastPictureGeometryV1,
  lastPictureLanesV1,
  lastPicturePointerV1,
  lastPictureStorageShortV1,
  pointLastPictureV1,
  readLastPictureV1,
  writeLastPictureV1,
  type LastPictureRecordV1,
  type LastPictureRecordsV1,
  type LastPictureV1,
  type LastPictureWindowV1,
} from "./🟦️.ts";

export { forgetLastPictureV1 };

export const LAST_PICTURE_QUIET_MS = 3_000;
export const LAST_PICTURE_PACE_MS = 5_000;
export const LAST_PICTURE_HANDOVER_MS = 10_000;
export const LAST_PICTURE_UNOPENED_MS = 45_000;
const NOTICE_MS = 4_000;
const CAMERA_KEYS = new Set(["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "+", "-", "="]);

export const LAST_PICTURE_TEXT_V1 = {
  opening: { en: "Opening…", de: "Wird geöffnet…" },
  view: { en: "This is your last saved view, read only. You can orbit, pan and zoom.", de: "Das ist Ihre zuletzt gespeicherte Ansicht, nur zum Ansehen. Drehen, Verschieben und Zoomen sind möglich." },
  notYet: { en: "The document is still opening. Objects, tools and commands work in a moment.", de: "Das Dokument wird noch geöffnet. Objekte, Werkzeuge und Befehle gehen gleich." },
  region: { en: "Last saved view while the document opens", de: "Zuletzt gespeicherte Ansicht, während das Dokument geöffnet wird" },
  progress: { en: "Reading the document", de: "Dokument wird gelesen" },
  rebuilding: { en: "Almost every record is read. Rebuilding the model.", de: "Fast alle Datensätze sind gelesen. Das Modell wird neu aufgebaut." },
  seconds: { en: "{seconds} s", de: "{seconds} s" },
} as const satisfies Readonly<Record<string, Readonly<Record<"en" | "de", string>>>>;

let records: LastPictureRecordsV1 | undefined;
export const sharedLastPictureRecordsV1 = (): LastPictureRecordsV1 => (records ??= indexedDbDerivedRecordsV1<LastPictureRecordV1>(globalThis.indexedDB));

function createFlag() {
  let value = false;
  const listeners = new Set<() => void>();
  return {
    get: (): boolean => value,
    subscribe: (listener: () => void): (() => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    set: (next: boolean): void => {
      if (next === value) return;
      value = next;
      for (const listener of [...listeners]) listener();
    },
  };
}

/** 🚩️ Whether a last picture covers the canvas, so the opening screen and its band stay out of the way. */
export const lastPictureShownV1 = createFlag();
export const useLastPictureShownV1 = (): boolean => React.useSyncExternalStore(lastPictureShownV1.subscribe, lastPictureShownV1.get, lastPictureShownV1.get);

/** 🔢️ The share of the records read, only while the program counts them and the number still says something: the work after the last records is long and uncounted. */
export function lastPicturePercentV1(opening: DocumentOpeningV1): number | null {
  if (opening?.kind !== "loading" || opening.phase !== "reading" || opening.total <= 0) return null;
  const percent = Math.floor((opening.completed / opening.total) * 100);
  return percent < 99 ? percent : null;
}

/** 🧱️ Whether the program is past its records and building the model from them. */
export const lastPictureRebuildingV1 = (opening: DocumentOpeningV1): boolean =>
  opening?.kind === "loading" && (opening.phase !== "reading" || (opening.total > 0 && lastPicturePercentV1(opening) === null));

/** 🚦️ What the opening of the pictured document means for the picture: keep it, replace it by the real windows, or drop it. */
export function lastPictureFateV1(opening: DocumentOpeningV1, documentId: string, begun: boolean, nowMs: number): "keep" | "replace" | "drop" {
  if (opening === null) return begun ? "replace" : "keep";
  if (opening.documentId !== documentId || opening.kind === "failed") return "drop";
  return nowMs - opening.movedAtMs >= OPENING_STALL_MS ? "drop" : "keep";
}

/** ⌨️ Whether a key stays with the page while the picture shows; every other one is answered with the notice. */
export function lastPictureKeyPassesV1(event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "isComposing" | "defaultPrevented">, target: Readonly<{ control: boolean; field: boolean; window: boolean }>): boolean {
  if (event.defaultPrevented || event.isComposing || event.key === "Tab" || event.key === "Shift" || event.key === "Control" || event.key === "Meta" || event.key === "Alt" || target.field) return true;
  if ((event.key === "Enter" || event.key === " ") && target.control) return true;
  return target.window && !event.ctrlKey && !event.metaKey && !event.altKey && CAMERA_KEYS.has(event.key);
}

const PictureWindow = React.memo(function PictureWindow({ held, content, documentId }: { readonly held: LastPictureWindowV1; readonly content: ReadonlyMap<string, unknown>; readonly documentId: string }) {
  const node = React.useMemo(
    () => ({ type: "component-scene", surfaceId: held.surfaceId, controllerId: held.controllerId, componentKind: "world-3d", world3d: { ...held.lanes, selectionJson: held.lanes.selectionJson ?? "{}", cameraJson: JSON.stringify(held.camera), meshContent: content } }) as unknown as ComponentSceneHostProps["node"],
    [held, content],
  );
  const ignore = React.useCallback(() => undefined, []);
  return (
    <WindowInstanceIdContext.Provider value={held.id}>
      <KeptViewDocumentContext.Provider value={documentId}>
        <World3dCameraSyncContext.Provider value={false}>
          <World3dHost node={node} onAction={ignore} />
        </World3dCameraSyncContext.Provider>
      </KeptViewDocumentContext.Provider>
    </WindowInstanceIdContext.Provider>
  );
});

export type LastPictureProps = Readonly<{
  folder: BrowserFolderV1;
  locale: string;
  records?: LastPictureRecordsV1;
  opening?: typeof documentOpeningV1;
  page?: string;
  children?: React.ReactNode;
}>;

/** 🖼️ Shows the picture of the document the page is about to open, only when it matches the saved bytes exactly. */
export function LastPictureViewV1({ folder, locale, records: held, opening = documentOpeningV1, page, children }: LastPictureProps): React.ReactElement | null {
  const [picture, setPicture] = React.useState<LastPictureV1 | null>(null);
  const state = React.useSyncExternalStore(opening.subscribe, opening.get, opening.get);
  const [notice, setNotice] = React.useState(0);
  const begun = React.useRef(false);
  const over = React.useRef(false);
  const content = React.useMemo(() => new Map(Object.entries(picture?.body.content ?? {})), [picture]);
  const navigated = React.useRef(new Set<string>());
  const text = (label: Readonly<Record<string, string>>) => localizedLabelTextV1(label, locale);

  const end = React.useCallback(() => {
    over.current = true;
    lastPictureShownV1.set(false);
    setPicture(null);
  }, []);

  React.useEffect(() => {
    let live = true;
    const pointer = lastPicturePointerV1();
    if (pointer === null || recoveryRepeatsV1(globalThis.sessionStorage, Date.now())) return undefined;
    void (async () => {
      const saved = await folder.read(pointer.key);
      const found = saved ? await readLastPictureV1(held ?? sharedLastPictureRecordsV1(), pointer.key, saved, page) : null;
      if (!live || over.current || found === null || found.record.documentId !== pointer.documentId || lastPictureFateV1(opening.get(), pointer.documentId, begun.current, Date.now()) !== "keep") return;
      lastPictureShownV1.set(true);
      setPicture(found);
    })().catch((error: unknown) => console.warn("[os-shell] no last picture", error));
    return () => {
      live = false;
      lastPictureShownV1.set(false);
    };
  }, [folder, held, opening, page]);

  if (state?.kind === "loading" && (picture === null || state.documentId === picture.record.documentId)) begun.current = true;

  React.useEffect(() => {
    if (picture === null) return undefined;
    const unsubscribe = pluginActorTraps.subscribe(end);
    const unopened = setTimeout(() => {
      if (!begun.current) end();
    }, LAST_PICTURE_UNOPENED_MS);
    return () => {
      unsubscribe();
      clearTimeout(unopened);
    };
  }, [picture, end]);

  const original = state?.kind === "loading" ? state.original : null;
  React.useEffect(() => {
    if (picture === null || original === null) return;
    void lastPictureDigestV1(original).then((digest) => {
      if (digest !== picture.record.digest) end();
    }, end);
  }, [picture, original, end]);

  React.useEffect(() => {
    if (picture === null) return undefined;
    const { documentId } = picture.record;
    const judge = () => {
      const fate = lastPictureFateV1(opening.get(), documentId, begun.current, Date.now());
      if (fate === "drop") end();
      return fate;
    };
    const fate = judge();
    if (fate !== "replace") {
      const timer = setInterval(judge, 1_000);
      return () => clearInterval(timer);
    }
    let frame = 0;
    const replace = () => {
      for (const pictured of world3dPicturedV1.all()) if (navigated.current.has(pictured.windowId)) handWorld3dCameraV1(pictured.windowId, pictured.camera);
      frame = requestAnimationFrame(() => (frame = requestAnimationFrame(end)));
    };
    const stands = () => {
      const real = world3dShownV1.all().filter((shown) => shown.documentId === documentId && shown.drawn);
      return picture.body.windows.every((window) => real.some((shown) => shown.windowId === window.id && shown.scene.instancesJson.length > 2 === window.lanes.instancesJson.length > 2));
    };
    let done = false;
    const settle = (late: boolean) => {
      if (done || (!late && !stands())) return;
      done = true;
      replace();
    };
    const unsubscribe = world3dShownV1.subscribe(() => settle(false));
    const late = setTimeout(() => settle(true), LAST_PICTURE_HANDOVER_MS);
    settle(false);
    return () => {
      unsubscribe();
      clearTimeout(late);
      cancelAnimationFrame(frame);
    };
  }, [picture, state === null, state?.kind, opening, end]);

  React.useEffect(() => {
    if (picture === null) return undefined;
    const keys = (event: KeyboardEvent) => {
      const at = event.target instanceof Element ? event.target : null;
      const within = at?.closest("[data-semio-last-picture-window]")?.getAttribute("data-semio-last-picture-window");
      const field = isEditableEventTarget(at);
      const control = isEditorControlTarget(at);
      if (lastPictureKeyPassesV1(event, { control, field, window: Boolean(within) })) {
        if (within && !field && !control && !event.defaultPrevented && !event.isComposing && CAMERA_KEYS.has(event.key)) navigated.current.add(within);
        return;
      }
      event.stopImmediatePropagation();
      setNotice(Date.now());
    };
    window.addEventListener("keydown", keys, true);
    return () => window.removeEventListener("keydown", keys, true);
  }, [picture]);

  React.useEffect(() => {
    if (notice === 0) return undefined;
    const timer = setTimeout(() => setNotice(0), NOTICE_MS);
    return () => clearTimeout(timer);
  }, [notice]);

  const [now, setNow] = React.useState(() => Date.now());
  React.useEffect(() => {
    if (picture === null) return undefined;
    const timer = setInterval(() => setNow(Date.now()), 1_000);
    return () => clearInterval(timer);
  }, [picture]);

  const press = React.useRef<{ x: number; y: number; moved: boolean } | null>(null);
  if (picture === null) return null;
  const percent = lastPicturePercentV1(state);
  const seconds = state?.kind === "loading" ? Math.max(0, Math.floor((now - state.startedAtMs) / 1_000)) : null;
  const { area, windows } = picture.body;
  const tell = () => setNotice(Date.now());
  return (
    <section aria-label={text(LAST_PICTURE_TEXT_V1.region)} data-semio-last-picture="" className="absolute z-[45] bg-background text-foreground" style={{ top: area.top, right: area.right, bottom: area.bottom, left: area.left }}>
      <style>{'#semio-boot[role="status"]{display:none!important}'}</style>
      <World3dPictureContext.Provider value={true}>
        {windows.map((shown) => (
          <div
            key={shown.id}
            data-semio-last-picture-window={shown.id}
            data-level="window"
            className="ui-surface absolute overflow-hidden outline outline-1 -outline-offset-1 outline-border"
            style={{ left: `${shown.x * 100}%`, top: `${shown.y * 100}%`, width: `${shown.width * 100}%`, height: `${shown.height * 100}%` }}
            onPointerDownCapture={(event) => (press.current = { x: event.clientX, y: event.clientY, moved: false })}
            onPointerMoveCapture={(event) => {
              if (!press.current || Math.hypot(event.clientX - press.current.x, event.clientY - press.current.y) < 5) return;
              press.current.moved = true;
              navigated.current.add(shown.id);
            }}
            onPointerUpCapture={() => {
              if (press.current && !press.current.moved) tell();
              press.current = null;
            }}
            onWheelCapture={() => navigated.current.add(shown.id)}
            onContextMenuCapture={(event) => {
              event.preventDefault();
              event.stopPropagation();
              tell();
            }}
            onDragOver={(event) => event.preventDefault()}
            onDrop={(event) => {
              event.preventDefault();
              tell();
            }}
          >
            <PictureWindow held={shown} content={content} documentId={picture.record.documentId} />
          </div>
        ))}
      </World3dPictureContext.Provider>
      <div className="pointer-events-none absolute inset-x-0 top-single z-50 flex flex-col items-center gap-single px-double">
        <div className="pointer-events-auto flex w-full max-w-md flex-col items-center gap-single border bg-background px-double py-single text-center text-sm">
          <p className="font-medium">
            <span role="status" aria-live="polite">{text(LAST_PICTURE_TEXT_V1.opening)}</span>
            {percent === null ? null : <span aria-hidden="true">{` ${percent} %`}</span>}
            {seconds === null ? null : <span aria-hidden="true" data-semio-last-picture-seconds="">{` · ${text(LAST_PICTURE_TEXT_V1.seconds).replace("{seconds}", String(seconds))}`}</span>}
          </p>
          {percent === null ? <progress className="w-full" aria-label={text(LAST_PICTURE_TEXT_V1.progress)} /> : <progress className="w-full" aria-label={text(LAST_PICTURE_TEXT_V1.progress)} value={percent} max={100} />}
          {lastPictureRebuildingV1(state) ? <p aria-live="polite">{text(LAST_PICTURE_TEXT_V1.rebuilding)}</p> : null}
          <p className="text-muted-foreground">{text(LAST_PICTURE_TEXT_V1.view)}</p>
          <p role="status" aria-live="polite" data-semio-last-picture-notice="" className={notice === 0 ? "sr-only" : "font-medium"}>{notice === 0 ? "" : text(LAST_PICTURE_TEXT_V1.notYet)}</p>
          {children}
        </div>
      </div>
    </section>
  );
}

export type LastPictureKeeperProps = Readonly<{
  folder: BrowserFolderV1;
  path: string;
  open: Readonly<{ documentId: string; clientInstanceId: string; saved: boolean }>;
  shell: () => HTMLElement | null;
  records?: LastPictureRecordsV1;
}>;

const idle = (task: () => void): void => void (typeof globalThis.requestIdleCallback === "function" ? globalThis.requestIdleCallback(task, { timeout: 2_000 }) : setTimeout(task, 0));

/** 📸️ Takes the picture of the open document after a save, once everything has been quiet for a moment, and only in the tab that writes it. */
export function LastPictureKeeperV1(props: LastPictureKeeperProps): null {
  const latest = React.useRef(props);
  latest.current = props;
  const { folder, path, open } = props;
  const { documentId, clientInstanceId, saved } = open;
  const writer = React.useRef(false);

  React.useEffect(() => {
    const key = browserDocumentKeyV1(path, documentId);
    pointLastPictureV1({ key, documentId });
    writer.current = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let writtenAt = 0;
    let written = "";
    let live = true;
    let busy = false;

    const take = async (): Promise<void> => {
      const { open: now, shell, records: held = sharedLastPictureRecordsV1() } = latest.current;
      if (!live || busy || !writer.current || !now.saved || documentOpeningV1.get() !== null) return;
      busy = true;
      try {
        if (lastPictureStorageShortV1(await globalThis.navigator?.storage?.estimate?.())) return await held.clear();
        const revision = world3dShownV1.revision();
        const bytes = await folder.read(key);
        if (!bytes || !live || revision !== world3dShownV1.revision()) return;
        const digest = await lastPictureDigestV1(bytes);
        if (!live || revision !== world3dShownV1.revision() || written === `${digest}/${revision}`) return;
        const root = shell();
        const canvas = root?.querySelector("[data-semio-canvas-area]");
        const windows = world3dShownV1.all().filter((window) => window.documentId === documentId && window.element !== null);
        if (!root || !canvas || windows.length === 0 || windows.some((window) => !window.drawn)) return;
        const geometry = lastPictureGeometryV1(root.getBoundingClientRect(), canvas.getBoundingClientRect(), windows.map((window) => window.element!.getBoundingClientRect()));
        const drawn = windows.map((window) => lastPictureLanesV1(window.scene));
        if (geometry === null || drawn.some((scene) => scene === null)) return;
        await writeLastPictureV1(held, {
          key,
          documentId,
          digest,
          takenAtMs: Date.now(),
          body: {
            area: geometry.area,
            windows: windows.map((window, index) => ({ id: window.windowId, surfaceId: window.surfaceId, controllerId: window.controllerId, ...geometry.windows[index]!, camera: window.camera, lanes: drawn[index]!.lanes })),
            content: Object.fromEntries(drawn.flatMap((scene) => [...scene!.content])),
          },
        });
        written = `${digest}/${revision}`;
      } finally {
        busy = false;
        writtenAt = Date.now();
      }
    };
    const schedule = (): void => {
      clearTimeout(timer);
      timer = setTimeout(() => idle(() => void take().catch((error: unknown) => console.warn("[os-shell] no last picture kept", error))), Math.max(LAST_PICTURE_QUIET_MS, writtenAt + LAST_PICTURE_PACE_MS - Date.now()));
    };
    const stopWriter = folder.observe((message) => {
      if (message.kind !== "writer" || message.key !== key || message.client !== latest.current.open.clientInstanceId) return;
      writer.current = message.writer;
      schedule();
    });
    const stopShown = world3dShownV1.subscribe(schedule);
    const stopOpening = documentOpeningV1.subscribe(schedule);
    window.addEventListener("resize", schedule);
    schedule();
    return () => {
      live = false;
      clearTimeout(timer);
      stopWriter();
      stopShown();
      stopOpening();
      window.removeEventListener("resize", schedule);
    };
  }, [folder, path, documentId, clientInstanceId]);

  React.useEffect(() => {
    if (saved) world3dShownV1.touch();
  }, [saved]);

  return null;
}
