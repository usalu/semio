/** 📜️ Bounded in-memory playground transitions, guarded against newer scene edits.
 * @see ../🟦️.tsx — replay is checked again by the authoritative journal
 */
import { useCallback, useRef, useState } from "react";
import { samePlayground, type Playground } from "../../💾️persistence/🟦️.ts";

/** 📏️ How many edits can be undone. */
export const HISTORY_LIMIT = 50;

type Transition = { readonly before: Playground; readonly after: Playground };

/** 📜️ Undo and redo only from the scene produced by the recorded transition. */
export function useHistory(current: () => Playground, replace: (playground: Playground, expected: Playground) => void): { readonly record: () => () => void; readonly undo: () => void; readonly redo: () => void; readonly canUndo: boolean; readonly canRedo: boolean; readonly blocked: boolean; readonly clear: () => void } {
  const past = useRef<Transition[]>([]);
  const future = useRef<Transition[]>([]);
  const [, bump] = useState(0);
  const record = useCallback(() => {
    const before = current();
    return () => {
      const after = current();
      if (samePlayground(before, after)) return;
      past.current = [...past.current.slice(-(HISTORY_LIMIT - 1)), { before, after }];
      future.current = [];
      bump((count) => count + 1);
    };
  }, [current]);
  const undo = useCallback(() => {
    const transition = past.current.at(-1), expected = current();
    if (transition === undefined || !samePlayground(expected, transition.after)) return;
    future.current = [...future.current, transition];
    past.current = past.current.slice(0, -1);
    replace(transition.before, expected);
    bump((count) => count + 1);
  }, [current, replace]);
  const redo = useCallback(() => {
    const transition = future.current.at(-1), expected = current();
    if (transition === undefined || !samePlayground(expected, transition.before)) return;
    past.current = [...past.current, transition];
    future.current = future.current.slice(0, -1);
    replace(transition.after, expected);
    bump((count) => count + 1);
  }, [current, replace]);
  const clear = useCallback(() => { past.current = []; future.current = []; bump((count) => count + 1); }, []);
  const scene = current(), previous = past.current.at(-1), next = future.current.at(-1);
  const canUndo = previous !== undefined && samePlayground(scene, previous.after);
  const canRedo = next !== undefined && samePlayground(scene, next.before);
  return { record, undo, redo, clear, canUndo, canRedo, blocked: !canUndo && !canRedo && (previous !== undefined || next !== undefined) };
}
