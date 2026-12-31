import { createContext } from "../../⚛️react-port/🟦️.ts";
import { resolveWindowActions } from "@semio-tech/framework";
import { CANVAS_VIEWPORT_ACTION } from "../📏️viewport-publication/🟦️.ts";

/** 📷️ Whether the mounted window declares a view action for camera publication. */
export const Canvas2dCameraSyncContext = createContext(true);

type RegisterCanvasPublication = (cancel: () => void) => (() => void) | null;

/** 🧷️ Registers pending camera publication against the window's mounted instance. */
export const Canvas2dCameraPublicationContext = createContext<RegisterCanvasPublication>(() => () => {});

/** 🔑️ Names the mounted window whose camera publications a caller can await. */
export const CameraPublicationScopeContext = createContext<string | null>(null);

const publications = new Map<string, Set<() => Promise<unknown>>>();

/** 📮️ Registers one mounted camera: `flush` publishes a debounced pose at once and settles with its acknowledgement, refusal or unmount. */
export function registerCameraPublication(scope: string, flush: () => Promise<unknown>): () => void {
  const owners = publications.get(scope) ?? new Set();
  publications.set(scope, owners.add(flush));
  return () => {
    owners.delete(flush);
    if (owners.size === 0 && publications.get(scope) === owners) publications.delete(scope);
  };
}

/** 🚧️ Resolves once every camera of `scope` has its latest pose published or given up. */
export async function awaitCameraPublication(scope: string): Promise<void> {
  await Promise.all([...(publications.get(scope) ?? [])].map((flush) => flush()));
}

/** 🪟️ Resolves camera ownership through the mounted window's declared action roster. */
export function allowsCanvas2dCameraSync(app: Parameters<typeof resolveWindowActions>[0], kind: Parameters<typeof resolveWindowActions>[1]): boolean {
  return resolveWindowActions(app, kind).some(action => action.id === "setCamera" && action.kind === "view");
}

const POINTER_ACTION_IDS: ReadonlySet<string> = new Set(["canvasPointerDown", "canvasPointerMove", "canvasPointerLeave", "canvasPointerUp", "canvasDoubleClick"]);

type Canvas2dWindowInput = { readonly pointerActions: ReadonlySet<string>; readonly catalogueDrag: boolean; readonly escape: boolean; readonly textHover: boolean; readonly camera: boolean; readonly viewport: boolean };

/** 🖱️ Published input ownership for the mounted canvas. Standalone hosts supply their own callbacks. */
export const Canvas2dWindowInputContext = createContext<Canvas2dWindowInput | null>(null);

/** 📜 Reads the same resolved action roster the addressed renderer window uses. */
export function resolveCanvas2dWindowInput(app: Parameters<typeof resolveWindowActions>[0], kind: Parameters<typeof resolveWindowActions>[1]): Canvas2dWindowInput {
  const resolved = resolveWindowActions(app, kind);
  const actions = new Set(resolved.map(action => action.id));
  return {
    pointerActions: new Set([...actions].filter(id => POINTER_ACTION_IDS.has(id))),
    catalogueDrag: actions.has("canvasDragOver") && actions.has("canvasDragLeave"),
    escape: actions.has("canvasEscape"),
    textHover: actions.has("textHover"),
    camera: actions.has("setCamera"),
    viewport: resolved.some(action => action.id === CANVAS_VIEWPORT_ACTION && action.kind === "view"),
  };
}
