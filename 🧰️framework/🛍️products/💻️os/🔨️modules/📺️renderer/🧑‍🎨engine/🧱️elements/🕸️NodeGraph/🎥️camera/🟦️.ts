/** 🎥️ The one camera law of a node-graph surface: the zoom range, what a wheel sample means (pan or zoom), zoom about the pointer, fit, keyboard zoom steps and keeping a node clear of floating controls.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. A screen point is `(world - camera) * zoom + size / 2`.
 */

/** 🔭️ The zoom range of every path: wheel, pinch, keys, fit and stored cameras. */
export const NODE_GRAPH_ZOOM_MIN = 0.05;
export const NODE_GRAPH_ZOOM_MAX = 8;
/** ➕️ One press of plus or minus. */
export const NODE_GRAPH_KEY_ZOOM_FACTOR = 1.25;
/** ⏲️ Wheel samples closer together than this belong to one gesture. */
export const NODE_GRAPH_WHEEL_GESTURE_GAP_MS = 140;
/** 🤏️ Zoom per pixel of a pinch or modified wheel sample, and the largest share one sample may carry. */
const PINCH_ZOOM_PER_PIXEL = 0.01;
const PINCH_PIXEL_LIMIT = 25;
/** 🖱️ Zoom of one mouse-wheel notch. */
const MOUSE_NOTCH_FACTOR = 1.2;

export type GraphCamera = { readonly x: number; readonly y: number; readonly zoom: number };
export type GraphViewSize = { readonly width: number; readonly height: number };
export type GraphScreenPoint = { readonly x: number; readonly y: number };
export type GraphRect = { readonly x: number; readonly y: number; readonly width: number; readonly height: number };
export type GraphWheelSample = {
  readonly deltaX: number;
  readonly deltaY: number;
  readonly deltaMode: number;
  readonly ctrlKey: boolean;
  readonly metaKey: boolean;
  readonly wheelDeltaY?: number;
  readonly timeStamp: number;
};
export type GraphWheelKind = "pan" | "pinch" | "mouse";

export function clampGraphZoom(zoom: number): number {
  return Math.min(NODE_GRAPH_ZOOM_MAX, Math.max(NODE_GRAPH_ZOOM_MIN, Number.isFinite(zoom) && zoom > 0 ? zoom : 1));
}

/** 🖱️ Tells a mouse wheel from a two-finger scroll. A held Ctrl or Cmd (which is also how a browser reports a trackpad pinch) zooms; line or page deltas and whole 120-unit wheel notches without horizontal travel are a mouse wheel; everything else pans. */
export function graphWheelKind(sample: GraphWheelSample): GraphWheelKind {
  if (sample.ctrlKey || sample.metaKey) return "pinch";
  if (sample.deltaMode !== 0) return "mouse";
  const notch = sample.wheelDeltaY ?? 0;
  return sample.deltaX === 0 && notch !== 0 && notch % 120 === 0 && notch !== -3 * sample.deltaY ? "mouse" : "pan";
}

/** 🔒️ Keeps the kind a gesture started with, so one scroll never flips between panning and zooming; a modifier always zooms. */
export function createGraphWheelClassifier(gapMs: number = NODE_GRAPH_WHEEL_GESTURE_GAP_MS) {
  let held: { kind: GraphWheelKind; at: number } | null = null;
  return (sample: GraphWheelSample): GraphWheelKind => {
    const fresh = graphWheelKind(sample);
    const kind = fresh === "pinch" || !held || held.kind === "pinch" || sample.timeStamp - held.at > gapMs ? fresh : held.kind;
    held = { kind, at: sample.timeStamp };
    return kind;
  };
}

function wheelPixels(delta: number, deltaMode: number): number {
  return deltaMode === 1 ? delta * 16 : deltaMode === 2 ? delta * 400 : delta;
}

/** 🔍️ The zoom factor of one zooming wheel sample, proportional to its movement. */
export function graphWheelZoomFactor(sample: GraphWheelSample, kind: "pinch" | "mouse"): number {
  if (kind === "mouse") {
    const notches = sample.deltaMode === 0 && sample.wheelDeltaY ? sample.wheelDeltaY / 120 : -wheelPixels(sample.deltaY, sample.deltaMode) / 48;
    return MOUSE_NOTCH_FACTOR ** Math.max(-3, Math.min(3, notches));
  }
  const pixels = wheelPixels(sample.deltaY, sample.deltaMode);
  return Math.exp(-Math.max(-PINCH_PIXEL_LIMIT, Math.min(PINCH_PIXEL_LIMIT, pixels)) * PINCH_ZOOM_PER_PIXEL);
}

/** 🎯️ Zooms by `factor` keeping the world point under `at` where it is. */
export function zoomGraphCameraAt(camera: GraphCamera, size: GraphViewSize, at: GraphScreenPoint, factor: number): GraphCamera {
  const before = clampGraphZoom(camera.zoom);
  const zoom = clampGraphZoom(before * factor);
  const offsetX = at.x - size.width / 2;
  const offsetY = at.y - size.height / 2;
  return { x: camera.x + offsetX / before - offsetX / zoom, y: camera.y + offsetY / before - offsetY / zoom, zoom };
}

/** ✋️ Scrolls the view by screen pixels; content moves against the delta, as a scrolled page does. */
export function panGraphCamera(camera: GraphCamera, deltaX: number, deltaY: number): GraphCamera {
  const zoom = clampGraphZoom(camera.zoom);
  return { x: camera.x + deltaX / zoom, y: camera.y + deltaY / zoom, zoom };
}

/** 🛞️ The camera after one wheel sample of an already classified kind. */
export function graphWheelCamera(camera: GraphCamera, size: GraphViewSize, at: GraphScreenPoint, sample: GraphWheelSample, kind: GraphWheelKind): GraphCamera {
  return kind === "pan" ? panGraphCamera(camera, wheelPixels(sample.deltaX, sample.deltaMode), wheelPixels(sample.deltaY, sample.deltaMode)) : zoomGraphCameraAt(camera, size, at, graphWheelZoomFactor(sample, kind));
}

/** 🛡️ Pans as little as needed so the world rectangle `box` lies inside the view with `margin` pixels to spare and under none of the floating `occluders` (screen rectangles). A box larger than the view is centred. */
export function revealGraphRect(camera: GraphCamera, size: GraphViewSize, box: GraphRect, occluders: readonly GraphRect[] = [], margin = 16): GraphCamera {
  const zoom = clampGraphZoom(camera.zoom);
  const screen = (): GraphRect => ({ x: (box.x - next.x) * zoom + size.width / 2, y: (box.y - next.y) * zoom + size.height / 2, width: box.width * zoom, height: box.height * zoom });
  const shift = (low: number, extent: number, view: number): number => (extent + margin * 2 > view ? low + extent / 2 - view / 2 : low < margin ? low - margin : low + extent > view - margin ? low + extent - view + margin : 0);
  let next: GraphCamera = { x: camera.x, y: camera.y, zoom };
  const first = screen();
  next = { x: next.x + shift(first.x, first.width, size.width) / zoom, y: next.y + shift(first.y, first.height, size.height) / zoom, zoom };
  for (const occluder of occluders) {
    const rect = screen();
    if (rect.x >= occluder.x + occluder.width || rect.x + rect.width <= occluder.x || rect.y >= occluder.y + occluder.height || rect.y + rect.height <= occluder.y) continue;
    const moves = [
      { x: rect.x + rect.width - occluder.x + margin, y: 0, room: occluder.x - margin >= rect.width + margin },
      { x: rect.x - (occluder.x + occluder.width) - margin, y: 0, room: size.width - occluder.x - occluder.width - margin >= rect.width + margin },
      { x: 0, y: rect.y + rect.height - occluder.y + margin, room: occluder.y - margin >= rect.height + margin },
      { x: 0, y: rect.y - (occluder.y + occluder.height) - margin, room: size.height - occluder.y - occluder.height - margin >= rect.height + margin }
    ].filter((move) => move.room).sort((left, right) => Math.abs(left.x + left.y) - Math.abs(right.x + right.y));
    if (moves[0]) next = { x: next.x + moves[0].x / zoom, y: next.y + moves[0].y / zoom, zoom };
  }
  return next;
}

export type GraphCameraDriverPorts = {
  readonly read: () => Promise<GraphCamera>;
  readonly write: (camera: GraphCamera) => void;
};

/** 🕹️ Applies camera steps of one gesture in order over a session that only answers asynchronously: the first step reads the live camera once, later steps build on the last written one, and {@link reset} forgets it when the gesture ends so the next one reads afresh. */
export function createGraphCameraDriver(ports: GraphCameraDriverPorts) {
  let camera: GraphCamera | null = null;
  let pending: ((camera: GraphCamera) => GraphCamera)[] = [];
  let generation = 0;
  let reading = false;
  const flush = (): void => {
    if (!camera || pending.length === 0) return;
    for (const step of pending) camera = step(camera);
    pending = [];
    ports.write(camera);
  };
  return {
    apply(step: (camera: GraphCamera) => GraphCamera): void {
      pending.push(step);
      if (camera) return flush();
      if (reading) return;
      reading = true;
      const mine = generation;
      void ports.read().then((value) => {
        if (mine !== generation) return;
        reading = false;
        camera = value;
        flush();
      }, () => {
        if (mine !== generation) return;
        reading = false;
        pending = [];
      });
    },
    reset(): void {
      generation += 1;
      reading = false;
      camera = null;
      pending = [];
    }
  };
}
