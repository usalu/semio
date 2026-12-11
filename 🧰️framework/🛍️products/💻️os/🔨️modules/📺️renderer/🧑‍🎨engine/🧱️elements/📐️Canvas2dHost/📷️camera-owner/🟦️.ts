import { createContext } from "../../⚛️react-port/🟦️.ts";
import { resolveWindowActions } from "@semio-tech/framework";

/** 📷️ Whether the mounted window declares a view action for camera publication. */
export const Canvas2dCameraSyncContext = createContext(true);

type RegisterCanvasPublication = (cancel: () => void) => (() => void) | null;

/** 🧷️ Registers pending camera publication against the window's mounted instance. */
export const Canvas2dCameraPublicationContext = createContext<RegisterCanvasPublication>(() => () => {});

/** 🪟️ Resolves camera ownership through the mounted window's declared action roster. */
export function allowsCanvas2dCameraSync(app: Parameters<typeof resolveWindowActions>[0], kind: Parameters<typeof resolveWindowActions>[1]): boolean {
  return resolveWindowActions(app, kind).some(action => action.id === "setCamera" && action.kind === "view");
}

const POINTER_ACTION_IDS: ReadonlySet<string> = new Set(["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick"]);

type Canvas2dWindowInput = { readonly pointerActions: ReadonlySet<string>; readonly catalogueDrag: boolean };

/** 🖱️ Published input ownership for the mounted canvas. Standalone hosts supply their own callbacks. */
export const Canvas2dWindowInputContext = createContext<Canvas2dWindowInput | null>(null);

/** 📜 Reads the same resolved action roster the addressed renderer window uses. */
export function resolveCanvas2dWindowInput(app: Parameters<typeof resolveWindowActions>[0], kind: Parameters<typeof resolveWindowActions>[1]): Canvas2dWindowInput {
  const actions = new Set(resolveWindowActions(app, kind).map(action => action.id));
  return {
    pointerActions: new Set([...actions].filter(id => POINTER_ACTION_IDS.has(id))),
    catalogueDrag: actions.has("canvasDragOver") && actions.has("canvasDragLeave"),
  };
}
