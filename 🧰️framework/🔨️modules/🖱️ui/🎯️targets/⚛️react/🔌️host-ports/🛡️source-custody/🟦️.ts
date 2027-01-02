import type { Payload } from "../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";

/** 🛡️ Keeps the display edges while the native source awaits independent geometry corroboration. */
export function sourceDisplayPayload(payload: Payload): Payload {
  return { version: payload.version, edges: payload.edges };
}
