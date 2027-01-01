import type { Payload } from "../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";

/** 🧷️ Keeps authored drawing edges without claiming that they certify an unverified native source. */
export function sourceDisplayPayload(payload: Payload): Payload {
  return payload.version === 1 ? payload : { version: 2, edges: payload.edges };
}

/** 🧭 Applies source custody only to the anchor carrying that source. */
export function sourceDisplayAnchor<T extends { readonly payload: Payload; readonly nativeSource: boolean }>(anchor: T): Omit<T, "payload"> & { readonly payload: Payload } {
  return anchor.nativeSource ? { ...anchor, payload: sourceDisplayPayload(anchor.payload) } : anchor;
}
