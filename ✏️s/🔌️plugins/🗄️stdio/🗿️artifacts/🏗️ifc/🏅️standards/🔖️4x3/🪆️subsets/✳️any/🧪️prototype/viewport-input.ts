import { clampPreviewZoom, type Camera } from "./render.ts";

export const initialCamera: Readonly<Camera> = { yaw: 0.7, pitch: 0.5, zoom: 1, panX: 0, panY: 0 };
const fixedViews = new Map<string, Pick<Camera, "yaw" | "pitch">>([
  ["top", { yaw: 0, pitch: Math.PI / 2 }],
  ["front", { yaw: 0, pitch: 0 }],
  ["side", { yaw: Math.PI / 2, pitch: 0 }],
]);

/** 🧭 Match the published camera against its fixed IFC axis views. */
export function viewportDirection(camera: Camera): string {
  for (const [view, fixed] of fixedViews) if (fixed.yaw === camera.yaw && fixed.pitch === camera.pitch) return view;
  return "orbit";
}
type Pointer = { x: number; y: number };
type Drag = Pointer & { pointer: number; origin: Pointer; moved: boolean; pan: boolean };

/** 🧭 Connect keyboard, drag, zoom and multi-touch gestures to the same viewport camera. */
export function connectViewportInput(
  canvas: HTMLCanvasElement,
  camera: Camera,
  redraw: () => void,
  pick: (x: number, y: number) => void,
  invalidatePick: () => void,
) {
  const touches = new Map<number, Pointer>();
  let drag: Drag | undefined;
  let panMode = false;
  const pan = (x: number, y: number) => {
    const side = Math.max(1, Math.min(canvas.clientWidth, canvas.clientHeight));
    camera.panX += x / side;
    camera.panY += y / side;
    redraw();
  };
  const zoom = (factor: number) => {
    camera.zoom = clampPreviewZoom(camera.zoom * factor);
    redraw();
  };
  const setDirection = (direction: string) => {
    const fixed = fixedViews.get(direction);
    if (!fixed && direction !== "orbit") return;
    Object.assign(camera, initialCamera, fixed);
    redraw();
  };
  const fit = () => { camera.zoom = 1; camera.panX = 0; camera.panY = 0; redraw(); };
  const togglePan = () => {
    panMode = !panMode;
    canvas.dataset.pan = String(panMode);
    return panMode;
  };
  const actions = {
    left: () => { camera.yaw -= 0.2; redraw(); },
    right: () => { camera.yaw += 0.2; redraw(); },
    up: () => { camera.pitch += 0.2; redraw(); },
    down: () => { camera.pitch -= 0.2; redraw(); },
    plus: () => zoom(1.2),
    minus: () => zoom(1 / 1.2),
  };
  const directions = {
    ArrowLeft: ["left", -32, 0],
    ArrowRight: ["right", 32, 0],
    ArrowUp: ["up", 0, -32],
    ArrowDown: ["down", 0, 32],
  } as const;

  canvas.onkeydown = event => {
    if (event.defaultPrevented || event.isComposing || event.altKey || event.ctrlKey || event.metaKey) return;
    const direction = Object.hasOwn(directions, event.key) ? directions[event.key as keyof typeof directions] : undefined;
    if (direction) {
      if (event.shiftKey || panMode) pan(direction[1], direction[2]);
      else actions[direction[0]]();
    } else if (event.key === "Home") fit();
    else if (event.key === "+" || event.key === "=") actions.plus();
    else if (event.key === "-") actions.minus();
    else return;
    event.preventDefault();
  };
  canvas.onpointerdown = event => {
    const position = { x: event.clientX, y: event.clientY };
    if (event.pointerType === "touch") {
      if (touches.size >= 2) return;
      touches.set(event.pointerId, position);
      if (touches.size === 2) {
        if (drag) drag.moved = true;
        canvas.setPointerCapture(event.pointerId);
        return;
      }
    }
    if (drag || (event.button !== 0 && event.button !== 1)) return;
    invalidatePick();
    const middleButton = event.button === 1;
    if (middleButton) event.preventDefault();
    drag = { ...position, pointer: event.pointerId, origin: position, moved: middleButton, pan: middleButton || event.shiftKey || panMode };
    canvas.setPointerCapture(event.pointerId);
  };
  canvas.onpointermove = event => {
    const pointer = event.pointerId, x = event.clientX, y = event.clientY;
    const touch = touches.get(pointer);
    if (touch) {
      touches.set(pointer, { x, y });
      if (touches.size === 2) {
        const partner = [...touches].find(([id]) => id !== pointer)![1];
        const from = Math.hypot(partner.x - touch.x, partner.y - touch.y);
        const to = Math.hypot(partner.x - x, partner.y - y);
        if (from > 1 && to > 1) zoom(to / from);
        pan((x - touch.x) / 2, (y - touch.y) / 2);
        return;
      }
    }
    if (!drag || drag.pointer !== pointer) return;
    if (!drag.moved && Math.hypot(x - drag.origin.x, y - drag.origin.y) <= 4) return;
    if (drag.pan) pan(x - drag.x, y - drag.y);
    else {
      camera.yaw += (x - drag.x) * 0.01;
      camera.pitch += (y - drag.y) * 0.01;
      redraw();
    }
    drag.x = x;
    drag.y = y;
    drag.moved = true;
  };
  const finishTouch = (pointer: number): boolean => {
    if (!touches.delete(pointer) || !touches.size) return false;
    const [next, point] = touches.entries().next().value!;
    drag = { ...point, pointer: next, origin: point, moved: true, pan: true };
    return true;
  };
  canvas.onpointerup = event => {
    if (finishTouch(event.pointerId) || !drag || drag.pointer !== event.pointerId) return;
    if (!drag.pan && !drag.moved && Math.hypot(event.clientX - drag.origin.x, event.clientY - drag.origin.y) <= 4) pick(event.clientX, event.clientY);
    drag = undefined;
  };
  canvas.onlostpointercapture = canvas.onpointercancel = event => {
    if (!finishTouch(event.pointerId) && drag?.pointer === event.pointerId) drag = undefined;
  };
  canvas.addEventListener("wheel", event => {
    event.preventDefault();
    zoom(Math.exp(-event.deltaY * 0.001));
  }, { passive: false });
  return { actions, fit, setDirection, togglePan };
}
