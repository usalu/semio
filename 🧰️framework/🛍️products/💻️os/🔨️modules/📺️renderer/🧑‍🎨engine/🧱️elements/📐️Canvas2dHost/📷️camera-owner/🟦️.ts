import { createContext } from "../../⚛️react-port/🟦️.ts";
import { resolveWindowActions } from "@semio-tech/framework";

/** 📷️ Whether the mounted window declares a view action for camera publication. */
export const Canvas2dCameraSyncContext = createContext(true);

/** 🪟️ Resolves camera ownership through the mounted window's declared action roster. */
export function allowsCanvas2dCameraSync(app: Parameters<typeof resolveWindowActions>[0], kind: Parameters<typeof resolveWindowActions>[1]): boolean {
  return resolveWindowActions(app, kind).some(action => action.id === "setCamera" && action.kind === "view");
}
