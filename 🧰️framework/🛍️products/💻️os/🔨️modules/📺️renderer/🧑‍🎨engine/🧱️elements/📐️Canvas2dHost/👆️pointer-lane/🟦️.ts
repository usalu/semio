/** 👆️ Canvas2dHost pointer lane: the pointer sample and extras, the dispatch contract and the gesture sample lane that coalesces canvas pointer moves. */
import { RELEASE_MARK_V1 } from "../../🏛️ShellHost/🧰️tool-choice/🟦️.ts";
import { GESTURE_WATCH_V1, type GestureWatchV1 } from "../🫥️lost-gesture/🟦️.ts";
import { type CanvasInputModifiers } from "@semio-tech/framework/canvas/react-renderer";
import type { MergeMode } from "@semio-tech/framework";
import { createGestureSampleLaneV1, type GestureSampleLaneV1 } from "../../🏛️ShellHost/🎯️input-ledger/🟦️.ts";

//#region 🔖️Canvas2dHost
//#region JsonLayersCanvasSession
//#region CanvasPointerGestureLane
/** 🎚️ Applies the persistent selection mode (the Utilities rail radios) to the held keys: a non-selective mode overrides plain clicks as `marqueeModeFromModifiers` does, so the app's modifier-to-merge policy sees it (additive = Shift, subtractive = Ctrl, invertive = both). */
export function modifiersForSelectionMode(modifiers: CanvasInputModifiers | undefined, mode: MergeMode | undefined): CanvasInputModifiers {
  const held = { shift: modifiers?.shift ?? false, ctrl: modifiers?.ctrl ?? false, meta: modifiers?.meta ?? false, alt: modifiers?.alt ?? false, ...(modifiers?.space === true ? { space: true } : {}), ...(modifiers?.pressure === undefined ? {} : { pressure: modifiers.pressure }), ...(modifiers?.pointerType === undefined ? {} : { pointerType: modifiers.pointerType }) };
  if (mode === "additive") return { ...held, shift: true, ctrl: false, meta: false };
  if (mode === "subtractive") return { ...held, shift: false, ctrl: true, meta: false };
  if (mode === "invertive") return { ...held, shift: true, ctrl: true, meta: false };
  return held;
}

/** 🖱️ One pointer sample: its logical CSS-pixel position, the keys held, and the WORLD position it maps to under the
 * camera at the moment it was sampled — a later camera move never re-maps a sample already taken. */
export type CanvasPointerSample = readonly [number, number, CanvasInputModifiers, number, number, number?, number?];

/** ⌨️ Copies keyboard state and the sample's world position (`world`) with the pointer position before dispatch is queued. */
export function pointerSample(x: number,y: number,modifiers: CanvasInputModifiers|undefined,world: { readonly x: number; readonly y: number }, viewport?: { readonly width: number; readonly height: number }): CanvasPointerSample {
  const held = modifiersForSelectionMode(modifiers, undefined);
  return viewport
    ? [x, y, held, world.x, world.y, viewport.width, viewport.height]
    : [x, y, held, world.x, world.y];
}

/** ⌨️ What a discrete gesture phase (`begin`/`end`) carries besides its sample: the button that pressed,
 * the modifiers held, and the viewport the sample is measured in — every field the pre-lane
 * `canvasPointerDown`/`canvasPointerUp` commands already carried. */
export type CanvasPointerExtra = {
  readonly button?: number;
  readonly shift: boolean;
  readonly ctrl: boolean;
  readonly meta: boolean;
  readonly alt: boolean;
  readonly width: number;
  readonly height: number;
  /** 🖊️ Pen pressure at the press. */
  readonly pressure?: number;
  /** 👆️ The kind of a pressing pointer that is not a mouse. */
  readonly pointerType?: "pen" | "touch";
  /** 📦️ The press opened a drag the host previews itself (the meta layer's `localDrag`): `begin` sends nothing and the one `end` carries the whole `path`. */
  readonly local?: boolean;
  readonly path?: readonly (readonly [number, number])[];
  readonly release?: number;
  readonly watch?: GestureWatchV1;
  /** 📏️ The ruler strip under the pointer at a press or release, named by the guide axis it pulls out. */
  readonly ruler?: "horizontal" | "vertical";
};

/** 📦️ What a local drag of `shape` sends on release: a rectangle only its two corners, a lasso its whole polyline, every ordered sample. */
export function localDragPath(shape: "rectangle" | "lasso", points: readonly (readonly [number, number])[]): readonly (readonly [number, number])[] {
  if (shape === "lasso") return points;
  const first = points[0];
  const last = points[points.length - 1];
  return first === undefined || last === undefined || points.length === 1 ? points : [first, last];
}

/** 🎞️ One run per animation frame however often it is asked: the pointer events of a frame collapse into one paint. `schedule`/`cancel` default to the page's `requestAnimationFrame`. */
export function createFrameCoalescer(run: () => void, schedule: (callback: () => void) => number = (callback) => globalThis.requestAnimationFrame(callback), cancel: (handle: number) => void = (handle) => globalThis.cancelAnimationFrame(handle)): { readonly request: () => void; readonly flush: () => void; readonly cancel: () => void } {
  let handle: number | null = null;
  const fire = (): void => {
    handle = null;
    run();
  };
  return {
    request() {
      if (handle === null) handle = schedule(fire);
    },
    flush() {
      if (handle !== null) cancel(handle);
      fire();
    },
    cancel() {
      if (handle === null) return;
      cancel(handle);
      handle = null;
    },
  };
}

/** 📤️ The host's action dispatcher as the lane needs it: RETURNS `onAction`'s promise, because the lane's
 * "at most one send in flight" gate is exactly that promise — a `void` dispatcher clears the gate on the
 * next microtask and gates nothing (the World3dHost wave-B33 lesson, same shape as `dispatchSettled`). */
export type CanvasPointerDispatch = (action: string, args?: Record<string, unknown>) => void | Promise<unknown>;

export type CanvasPointerGestureLane = GestureSampleLaneV1<CanvasPointerSample, CanvasPointerExtra> & { readonly offerThreshold: (sample: CanvasPointerSample) => void };

/** 🧵️ Whether every captured sample of a gesture under `utility` is part of what it means: the stroke of pencil, brush and eraser and the region of the lasso. */
export function keepsGesturePathV1(utility: string | null | undefined): boolean {
  return utility === "pencil" || utility === "brush" || utility === "eraser" || utility === "selectLasso";
}

/** 🖱️ The `Canvas2dHost` gesture lane (design §2 D): every DOM pointer event used to be ONE guest round
 * trip (`canvasPointerDown` / `canvasPointerMove` / `canvasPointerUp`), so a one-second marquee at 60 Hz
 * queued ~60 commands and drained for 1–3 s after mouseup. Through `createGestureSampleLaneV1` the same
 * three commands are still the only wire (additive fields only), but:
 *   - every `pointermove` offered while a send is out is APPENDED to one owed `canvasPointerMove` whose
 *     `samples` (`[x, y][]`, oldest first) carry the whole batch and whose `x`/`y` stay the LAST sample,
 *     so a guest that ignores `samples` keeps today's semantics with fewer calls;
 *   - `begin` / `end` are discrete and ordered behind every owed sample — an `end` never overtakes a move;
 *   - a stalled batch never queues stale moves: it holds the newest `GESTURE_LANE_MAX_BATCH_V1` samples (latest wins), so the
 *     guest sees where the pointer is, not where it was seconds ago;
 *   - a cancel (pointer left the canvas, capture lost) is `canvasPointerUp { cancelled: true }`, never a
 *     forged release;
 *   - every command carries `worldX`/`worldY` (its sample's world position) and a move its `worldSamples`
 *     (`[x, y][]` beside `samples`), exactly as the wgpu host sends them, so a guest maps a sample to its own
 *     content without knowing the host's camera.
 * `width`/`height` accompany each sampled viewport; batches spanning a resize are sent in viewport order. */
export function createCanvasPointerGestureLane(dispatch: CanvasPointerDispatch, size: () => { readonly width: number; readonly height: number }, keepsPath: () => boolean = () => false): CanvasPointerGestureLane {
  const send = (samples: readonly CanvasPointerSample[]) => {
    const last = samples[samples.length - 1];
    const viewport = size();
    return dispatch("canvasPointerMove", { x: last[0], y: last[1], worldX: last[3], worldY: last[4], ...last[2], width: last[5] ?? viewport.width, height: last[6] ?? viewport.height, samples: samples.map(([x, y]) => [x, y]), worldSamples: samples.map((sample) => [sample[3], sample[4]]), ...(samples.some((sample) => sample[2].pressure !== undefined) ? { pressures: samples.map((sample) => sample[2].pressure ?? last[2].pressure ?? 0.5) } : {}) });
  };
  const lane = createGestureSampleLaneV1<CanvasPointerSample, CanvasPointerExtra>({
    send(item) {
      switch (item.phase) {
        case "begin": {
          const { sample, extra } = item;
          if (extra.local) return undefined;
          return dispatch("canvasPointerDown", { x: sample[0], y: sample[1], worldX: sample[3], worldY: sample[4], button: extra.button, shift: extra.shift, ctrl: extra.ctrl, meta: extra.meta, alt: extra.alt, width: extra.width, height: extra.height, ...(extra.pressure === undefined ? {} : { pressure: extra.pressure }), ...(extra.pointerType === undefined ? {} : { pointerType: extra.pointerType }), ...(extra.ruler === undefined ? {} : { ruler: extra.ruler }) });
        }
        case "live": {
          const samples = item.samples;
          if (samples.length === 0) return undefined;
          const differs = (a: CanvasPointerSample, b: CanvasPointerSample) => a[5] !== b[5] || a[6] !== b[6];
          let boundary = 1;
          while (boundary < samples.length && !differs(samples[0], samples[boundary])) boundary += 1;
          if (boundary === samples.length) return send(samples);
          return (async () => {
            let fault: unknown;
            let start = 0;
            while (start < samples.length) {
              let end = start + 1;
              while (end < samples.length && !differs(samples[start], samples[end])) end += 1;
              try { await send(samples.slice(start, end)); } catch (error) { fault ??= error; }
              start = end;
            }
            if (fault !== undefined) throw fault;
          })();
        }
        case "end": {
          const { sample, extra } = item;
          const delivery = dispatch("canvasPointerUp", { x: sample[0], y: sample[1], worldX: sample[3], worldY: sample[4], shift: extra.shift, ctrl: extra.ctrl, meta: extra.meta, alt: extra.alt, width: extra.width, height: extra.height, cancelled: false, ...(extra.release === undefined ? {} : { [RELEASE_MARK_V1]: extra.release }), ...(extra.watch ? { [GESTURE_WATCH_V1]: extra.watch } : {}), ...(extra.path === undefined ? {} : { path: extra.path.map(([x, y]) => [x, y]) }), ...(extra.ruler === undefined ? {} : { ruler: extra.ruler }) });
          const { watch } = extra;
          if (watch === undefined) return delivery;
          return Promise.resolve(delivery).then(outcome => {
            if (outcome === null || typeof outcome !== "object" || !("kind" in outcome)) return;
            if (outcome.kind === "superseded" || (outcome.kind === "refused" && "reason" in outcome && outcome.reason !== "completion-unconfirmed")) watch.lost();
          });
        }
        case "cancel": {
          const viewport = size();
          return dispatch("canvasPointerUp", { x: item.sample?.[0] ?? 0, y: item.sample?.[1] ?? 0, worldX: item.sample?.[3] ?? 0, worldY: item.sample?.[4] ?? 0, shift: false, ctrl: false, meta: false, alt: false, width: viewport.width, height: viewport.height, cancelled: true });
        }
      }
    },
    overflow: () => (keepsPath() ? "split" : "newest"),
    onFault: (error) => console.warn(`canvas2d gesture lane: ${error instanceof Error ? error.message : String(error)}`),
  });
  return Object.assign(lane, { offerThreshold: (sample: CanvasPointerSample) => lane.after(() => send([sample])) });
}
//#endregion CanvasPointerGestureLane
//#endregion JsonLayersCanvasSession
//#endregion 🔖️Canvas2dHost
