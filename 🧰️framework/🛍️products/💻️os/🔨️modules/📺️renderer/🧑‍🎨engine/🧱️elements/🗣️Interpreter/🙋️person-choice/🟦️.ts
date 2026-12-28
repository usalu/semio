/** 🙋️ Marks what a scene host dispatches as a deliberate choice of the person: a menu row, a finished drawing, a dropped feature. The
 * {@link ../🔌️surface-bridge/🟦️.tsx | surface bridge} stamps such an input `user`, so its refusal is shown; pointer and camera streams stay `gesture` and are only logged. */
let depth = 0;

/** 🙋️ Runs `dispatch`; every action dispatched before it returns counts as chosen. */
export function asPersonChoice<T>(dispatch: () => T): T {
  depth++;
  try {
    return dispatch();
  } finally {
    depth--;
  }
}

/** 🏷️ The origin of an action dispatched right now. */
export const sceneInputOrigin = (): "user" | "gesture" => (depth > 0 ? "user" : "gesture");
