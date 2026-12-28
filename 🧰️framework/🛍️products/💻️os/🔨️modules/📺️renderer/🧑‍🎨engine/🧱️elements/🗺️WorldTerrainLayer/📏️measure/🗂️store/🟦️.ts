/** 🗂️ The ephemeral state of one viewport's measurement and the rule that tells a click, a double click and a camera drag apart. */
import { terrainPointerInterrupts, terrainPointerSlop } from "../../👆️pointer/🟦️.ts";
import type { TerrainMeasurePoint } from "../🟦️.ts";

export const TERRAIN_MEASURE_MAXIMUM_POINTS = 200;

export type TerrainMeasureState = {
  readonly points: readonly TerrainMeasurePoint[];
  readonly pointer: TerrainMeasurePoint | null;
  readonly closed: boolean;
  readonly finished: boolean;
  readonly reference: number | null;
  readonly full: boolean;
};

export type TerrainMeasureStore = ReturnType<typeof createTerrainMeasureStore>;

const EMPTY: TerrainMeasureState = { points: [], pointer: null, closed: false, finished: false, reference: null, full: false };

export function createTerrainMeasureStore() {
  let state = EMPTY;
  const listeners = new Set<() => void>();
  const publish = (next: TerrainMeasureState): void => {
    if (JSON.stringify(state) === JSON.stringify(next)) return;
    state = next;
    for (const listener of listeners) listener();
  };
  const same = (a: TerrainMeasurePoint | undefined, b: TerrainMeasurePoint): boolean => a !== undefined && a[0] === b[0] && a[1] === b[1];
  return {
    get: (): TerrainMeasureState => state,
    subscribe: (listener: () => void): (() => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    pick: (point: TerrainMeasurePoint): void => {
      const points = state.finished ? [] : state.points;
      if (same(points.at(-1), point)) return;
      if (points.length >= TERRAIN_MEASURE_MAXIMUM_POINTS) return publish({ ...state, full: true });
      publish({ ...state, points: [...points, point], finished: false, full: false });
    },
    set: (points: readonly TerrainMeasurePoint[]): void => publish({ ...state, points: points.slice(0, TERRAIN_MEASURE_MAXIMUM_POINTS), finished: points.length > 1, full: points.length > TERRAIN_MEASURE_MAXIMUM_POINTS }),
    finish: (): void => {
      if (state.points.length > 1) publish({ ...state, finished: true });
    },
    undo: (): void => publish({ ...state, points: state.points.slice(0, -1), finished: false, full: false }),
    close: (closed: boolean): void => publish({ ...state, closed }),
    referTo: (reference: number | null): void => publish({ ...state, reference }),
    hover: (pointer: TerrainMeasurePoint | null): void => publish({ ...state, pointer }),
    clear: (): void => publish({ ...EMPTY, closed: state.closed }),
  };
}

const CLICK_SLOP_PIXELS = 4;
const DOUBLE_CLICK_MILLISECONDS = 400;

export type TerrainMeasureClick = "click" | "double" | null;

/** 🖱️ Tells a click from a camera drag: the press must end where it began, with no second pointer in between. A second click at the same place shortly after is a double click. */
export class TerrainMeasurePress {
  private press: { readonly pointer: number; readonly x: number; readonly y: number; readonly type: string } | undefined;
  private last: { readonly x: number; readonly y: number; readonly at: number } | undefined;

  begin(pointer: number, x: number, y: number, primary: boolean, type = "mouse"): void {
    if (this.press && !terrainPointerInterrupts(this.press.type, type)) return;
    this.press = primary ? { pointer, x, y, type } : undefined;
  }

  /** ✋️ A pointer that went down anywhere, or was cancelled, ends the press it does not belong to. */
  interrupt(pointer: number, type: string): void {
    if (this.press && this.press.pointer !== pointer && terrainPointerInterrupts(this.press.type, type)) this.press = undefined;
  }

  cancel(pointer: number): void {
    if (this.press?.pointer === pointer) this.press = undefined;
  }

  finish(pointer: number, x: number, y: number, at = performance.now()): TerrainMeasureClick {
    const press = this.press;
    if (!press || press.pointer !== pointer) return null;
    this.press = undefined;
    const slop = terrainPointerSlop(press.type, CLICK_SLOP_PIXELS);
    if (Math.hypot(x - press.x, y - press.y) > slop) return null;
    const last = this.last;
    const double = last !== undefined && at - last.at <= DOUBLE_CLICK_MILLISECONDS && Math.hypot(x - last.x, y - last.y) <= slop;
    this.last = double ? undefined : { x, y, at };
    return double ? "double" : "click";
  }
}
