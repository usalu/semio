/** 🤏️ Pointer drag and drop for task interactions — mouse, pen and touch through one Pointer Events path.
 *
 * Drop zones are plain elements carrying `data-course-drop="<zone>"`. A drag starts at once on a grip (and anywhere on
 * the item under a mouse) and, under a finger or a pen, after a short still press anywhere else on the item, so that the
 * page still scrolls over items; moving before the press is over leaves the gesture to the browser. The dragged item is
 * detached: its source keeps its room and an inert glass copy travels one layer above the page, placed by one transform
 * per frame and, under a finger, lifted above it. The zone meant is the one nearest to the carried copy (to the pointer
 * of a mouse) among the zones that accept it and can be seen, with hysteresis; it is marked before release, and among
 * sibling rows the edge on which the item lands is marked too. Holding the pointer at the top or bottom of the visible
 * page scrolls it. Escape, a second finger, a cancelled pointer, rotation and leaving the page abandon the drag and the
 * item returns. Every interaction also has a tap path and a keyboard path in its task component; dragging is one more
 * way, so the copy and the marks are hidden from assistive technology. The decisions are pure functions in
 * `🧮️decisions`.
 *
 * `touch-action` is settled when a finger touches, so a press that turns into a drag keeps the page still by refusing
 * the `touchmove`s that follow through a listener that is not passive.
 *
 * @see https://w3c.github.io/pointerevents/#determining-supported-direct-manipulation-behavior
 * @see https://developer.mozilla.org/en-US/docs/Web/API/EventTarget/addEventListener#passive
 */

import { CARRIED_EVENT } from "./📣️carried/🟦️.ts";
import { PRESS_DELAY_MS, aimPoint, chooseZone, distanceToBox, edgeSpeed, insertionEdge, liftedTop, movedEnough, pressOutcome, usableBand, type ZoneBox } from "./🧮️decisions/🟦️.ts";

export * from "./🧮️decisions/🟦️.ts";

const BUZZ_PICKED_MS = 15;
const BUZZ_DROPPED_MS = 8;
const CLICK_AFTER_DRAG_MS = 400;


/** 🎯️ The drop zone under a viewport point, if any. */
export function dropZoneAt(x: number, y: number): string | undefined {
  const element = typeof document.elementFromPoint === "function" ? document.elementFromPoint(x, y) : null;
  return element?.closest<HTMLElement>("[data-course-drop]")?.dataset.courseDrop;
}

/** 📳️ A short tap of the vibration motor, where the device has one. */
function buzz(milliseconds: number): void {
  try {
    navigator.vibrate?.(milliseconds);
  } catch {
    return;
  }
}

/** 🙊️ Swallows the click a browser sends after the release that ended a drag. */
function swallowClick(): void {
  const swallow = (click: Event): void => {
    click.preventDefault();
    click.stopPropagation();
    done();
  };
  const done = (): void => {
    window.clearTimeout(timer);
    window.removeEventListener("click", swallow, true);
    window.removeEventListener("pointerdown", done, true);
  };
  const timer = window.setTimeout(done, CLICK_AFTER_DRAG_MS);
  window.addEventListener("click", swallow, true);
  window.addEventListener("pointerdown", done, true);
}

/** 🙊️ For a drag abandoned while its pointer is still down: swallows the click of that pointer's release, and nothing
 * later — a cancelled pointer or the next press withdraws it. */
function swallowAfterRelease(owns: (pointer: PointerEvent) => boolean): void {
  const released = (pointer: PointerEvent): void => {
    if (!owns(pointer)) return;
    done();
    swallowClick();
  };
  const cancelled = (pointer: PointerEvent): void => {
    if (owns(pointer)) done();
  };
  const done = (): void => {
    window.removeEventListener("pointerup", released, true);
    window.removeEventListener("pointercancel", cancelled, true);
    window.removeEventListener("pointerdown", done, true);
  };
  window.addEventListener("pointerup", released, true);
  window.addEventListener("pointercancel", cancelled, true);
  window.addEventListener("pointerdown", done, true);
}

/** 🛗️ What may be scrolled under a held pointer: the ancestors that scroll themselves and the page — never a shell that
 * only clips. */
function dragScrollports(source: HTMLElement): HTMLElement[] {
  const page = document.scrollingElement as HTMLElement | null;
  const ports: HTMLElement[] = [];
  for (let element = source.parentElement; element !== null && element !== page && element !== document.body; element = element.parentElement) {
    if (/^(auto|scroll)$/u.test(window.getComputedStyle(element).overflowY)) ports.push(element);
  }
  return page ? [...ports, page] : ports;
}

/** 👻️ An inert copy of `source` that looks like it, in an empty copy of the list it lies in: the list is the room its
 * rows lay themselves out for (a container query), so the copy keeps the layout of its source — one line or two —
 * wherever it is carried. Of the list only its classes are kept: a list that is a shared-border group or cell is positioned by the border
 * compositor, which would put the copy back into the flow of the page instead of at the pointer. Cloning a node does not carry over what a select currently shows, so every select of the
 * copy is given the value of the one it copies.
 * @see https://html.spec.whatwg.org/multipage/form-elements.html#the-select-element — no cloning steps
 * @see ../../🎨️.css — `.course-rows` */
function ghostOf(source: HTMLElement): HTMLElement {
  const copy = source.cloneNode(true) as HTMLElement;
  const shown = source.querySelectorAll("select");
  copy.querySelectorAll("select").forEach((select, index) => (select.value = shown[index]!.value));
  copy.removeAttribute("id");
  for (const element of copy.querySelectorAll("[id]")) element.removeAttribute("id");
  for (const element of [copy, ...copy.querySelectorAll("*")]) for (const own of element.getAttributeNames()) if (own.startsWith("data-shared-border")) element.removeAttribute(own);
  copy.style.width = `${source.getBoundingClientRect().width}px`;
  copy.classList.add("ui-glass");
  copy.setAttribute("data-level", "menu");
  copy.setAttribute("data-glass-chip", "");
  const room = source.parentElement;
  const ghost = room === null ? document.createElement("div") : (room.cloneNode(false) as HTMLElement);
  for (const own of ghost.getAttributeNames()) if (own !== "class") ghost.removeAttribute(own);
  ghost.classList.add("course-drag-ghost");
  ghost.setAttribute("aria-hidden", "true");
  ghost.setAttribute("inert", "");
  if (room !== null) ghost.style.width = `${room.getBoundingClientRect().width}px`;
  ghost.append(copy);
  return ghost;
}

/** 📌️ Pins `id` to `target` so the drag keeps the pointer when the finger leaves the grip; a pointer the
 * browser does not know (a synthetic press) is passed over. */
function holdPointer(target: Element, id: number | undefined): void {
  if (id === undefined) return;
  const capture = target as Element & { setPointerCapture?: (pointerId: number) => void };
  if (typeof capture.setPointerCapture !== "function") return;
  try {
    capture.setPointerCapture(id);
  } catch {
    return;
  }
}

/** 📎️ Gives `id` back when the drag ends. */
function releasePointer(target: Element, id: number | undefined): void {
  if (id === undefined) return;
  const capture = target as Element & { hasPointerCapture?: (pointerId: number) => boolean; releasePointerCapture?: (pointerId: number) => void };
  if (typeof capture.releasePointerCapture !== "function") return;
  try {
    if (capture.hasPointerCapture?.(id) === false) return;
    capture.releasePointerCapture(id);
  } catch {
    return;
  }
}

/** 🧰️ The chrome heights the shell publishes on the client's root. */
function chromeOf(host: HTMLElement): { readonly top: number; readonly bottom: number } {
  const style = window.getComputedStyle(host);
  const pixels = (name: string): number => Number.parseFloat(style.getPropertyValue(name)) || 0;
  return { top: pixels("--course-clear-top"), bottom: pixels("--course-clear-bottom") };
}

/** 👁️ The band of the viewport in which `port` shows the task: inside the port and the page chrome, below the run's
 * sticky head, above its sticky foot and the dock. */
function visibleBand(port: HTMLElement | undefined, host: HTMLElement): { readonly top: number; readonly bottom: number } {
  const chrome = chromeOf(host);
  const bounds = port === undefined || port === document.scrollingElement ? undefined : port.getBoundingClientRect();
  const measured = bounds !== undefined && bounds.height > 0 ? bounds : undefined;
  const head = host.querySelector(".course-run-top")?.getBoundingClientRect();
  const foot = host.querySelector(".course-task-nav")?.getBoundingClientRect();
  const dock = host.querySelector(".course-tray")?.getBoundingClientRect();
  return usableBand({
    viewport: window.innerHeight,
    portTop: measured?.top ?? 0,
    portBottom: measured?.bottom ?? window.innerHeight,
    clearTop: chrome.top,
    clearBottom: chrome.bottom,
    head: head !== undefined && head.height > 0 && head.bottom < window.innerHeight / 2 ? head.bottom : undefined,
    foot: foot !== undefined && foot.height > 0 && foot.top > window.innerHeight / 2 ? foot.top : undefined,
    dock: dock !== undefined && dock.height > 0 ? dock.top : undefined,
  });
}

/** 🛬️ The box of the dock of places, while there is one with room. */
function dockOf(host: HTMLElement): { readonly element: HTMLElement; readonly box: DOMRect } | undefined {
  const element = host.querySelector<HTMLElement>(".course-tray");
  const box = element?.getBoundingClientRect();
  return element === null || box === undefined || box.height <= 0 ? undefined : { element, box };
}

/** 🗺️ The places of a task: its drop zones and their duplicates in the dock. */
const PLACES = "[data-course-drop], [data-course-tray]";

/** 🏷️ The zone an element stands for. */
function zoneOf(element: HTMLElement): string {
  return (element.dataset.courseDrop ?? element.dataset.courseTray)!;
}

/** 🧲️ Of the elements that stand for one zone, the one nearest to `(x, y)`. */
function nearestOf(elements: readonly HTMLElement[], x: number, y: number): HTMLElement | null {
  let best: HTMLElement | null = null;
  let bestDistance = Number.POSITIVE_INFINITY;
  for (const element of elements) {
    const distance = distanceToBox(x, y, element.getBoundingClientRect());
    if (distance < bestDistance) [best, bestDistance] = [element, distance];
  }
  return best;
}

/** ⚙️ How a drag starts and where it may end: `hold` picks the item up only after a still press (a finger on the item
 * itself), else the first movement does; `accepts` names the zones the item may be dropped on (all of its task unless
 * said otherwise); `onMove` says that the picked up item has really moved — until then the press is still a tap, and its
 * release is left to click — and `onEnd` that it has landed or gone back. */
export interface PointerDragOptions {
  readonly hold?: boolean;
  readonly accepts?: (zone: string) => boolean;
  readonly onLift?: () => void;
  readonly onMove?: () => void;
  readonly onEnd?: () => void;
}

/** 🖱️ Starts a pointer drag of the item around `event.currentTarget` (its nearest `[data-course-drag]` ancestor);
 * `onDrop` receives the zone it is released on. Returns the function that abandons the drag — its listeners, copy and
 * marks go, `onDrop` is never called — for whoever must end it before the pointer does. */
export function startPointerDrag(
  event: { readonly button: number; readonly clientX: number; readonly clientY: number; readonly pointerId?: number; readonly pointerType?: string; readonly currentTarget: Element; preventDefault(): void },
  onDrop: (zone: string) => void,
  options: PointerDragOptions = {},
): () => void {
  if (event.button !== 0) return () => undefined;
  const hold = options.hold === true;
  const finger = event.pointerType === "touch" || event.pointerType === "pen";
  if (!hold) event.preventDefault();
  const holder = event.currentTarget as HTMLElement;
  const source = holder.closest<HTMLElement>("[data-course-drag]") ?? holder;
  const host = source.closest<HTMLElement>(".course-app") ?? document.body;
  const places = source.closest<HTMLElement>(".course-task") ?? host;
  const own = source.dataset.courseDrop;
  const origin = { x: event.clientX, y: event.clientY };
  const width = window.innerWidth;
  const marks = new Set<HTMLElement>();
  let point = origin;
  let bounds = source.getBoundingClientRect();
  let ghost: HTMLElement | undefined;
  let height = 0;
  let scrollports: readonly HTMLElement[] = [];
  let moved = false;
  let meant: string | undefined;
  let marked: HTMLElement | null = null;
  let timer: number | undefined;
  let frame: number | undefined;
  let previousFrame: number | undefined;
  let finished = false;

  const owns = (pointer: PointerEvent): boolean => event.pointerId === undefined || event.pointerId === pointer.pointerId;
  const accepts = (zone: string): boolean => options.accepts?.(zone) ?? true;

  const place = (): { readonly x: number; readonly y: number } => {
    const dx = point.x - origin.x;
    if (!finger) return { x: bounds.left + dx, y: bounds.top + point.y - origin.y };
    const ceiling = visibleBand(scrollports[0], host).top;
    return { x: Math.min(Math.max(0, bounds.left + dx), Math.max(0, window.innerWidth - bounds.width)), y: liftedTop(point.y, origin.y - bounds.top, height, ceiling) };
  };

  const probe = (): { readonly x: number; readonly y: number } => {
    if (!finger) return point;
    const at = place();
    return aimPoint(point, { x: at.x + bounds.width / 2, y: at.y + height / 2 }, dockOf(host)?.box);
  };

  const zones = (): { readonly boxes: ZoneBox[]; readonly elements: Map<string, readonly HTMLElement[]> } => {
    const band = visibleBand(scrollports[0], host);
    const dock = dockOf(host)?.box;
    const overDock = finger && dock !== undefined && distanceToBox(point.x, point.y, dock) === 0;
    const boxes: ZoneBox[] = [];
    const elements = new Map<string, HTMLElement[]>();
    for (const element of places.querySelectorAll<HTMLElement>(PLACES)) {
      const zone = zoneOf(element);
      if (!accepts(zone)) continue;
      const box = element.getBoundingClientRect();
      elements.set(zone, [...(elements.get(zone) ?? []), element]);
      const docked = element.closest(".course-tray") !== null;
      if (overDock && !docked) continue;
      const within = docked ? (dock ?? band) : band;
      boxes.push({ id: zone, left: box.left, right: box.right, top: Math.max(box.top, within.top), bottom: Math.min(box.bottom, within.bottom) });
    }
    return { boxes, elements };
  };

  const mark = (element: HTMLElement | null): void => {
    if (element === marked) return;
    marked?.classList.remove("course-drop-active");
    marked?.removeAttribute("data-course-insert");
    marked = element;
    if (element === null) return;
    element.classList.add("course-drop-active");
    const row = element.parentElement;
    if (own === undefined || row === null || row !== source.parentElement) return;
    const rows = [...row.children];
    const edge = insertionEdge(rows.indexOf(source), rows.indexOf(element));
    if (edge !== undefined) element.setAttribute("data-course-insert", edge);
  };

  const render = (): void => {
    if (ghost === undefined) return;
    const at = place();
    ghost.style.transform = `translate3d(${at.x}px, ${at.y}px, 0)`;
    if (!moved) return;
    const { boxes, elements } = zones();
    const aim = probe();
    meant = chooseZone(aim.x, aim.y, boxes, meant);
    mark(meant === undefined || meant === own ? null : nearestOf(elements.get(meant) ?? [], aim.x, aim.y));
  };

  const speedOf = (): { readonly port: HTMLElement; readonly speed: number } | undefined => {
    if (!moved) return undefined;
    const dock = dockOf(host);
    if (dock !== undefined && distanceToBox(point.x, point.y, dock.box) === 0) {
      const { element, box } = dock;
      const speed = edgeSpeed(point.y, box.top, box.bottom, element.scrollTop, element.scrollHeight - element.clientHeight - element.scrollTop);
      return speed === 0 ? undefined : { port: element, speed };
    }
    for (const port of scrollports) {
      const band = visibleBand(port, host);
      const above = port.scrollTop;
      const below = port.scrollHeight - port.clientHeight - port.scrollTop;
      const speed = edgeSpeed(point.y, band.top, band.bottom, above, below);
      if (speed !== 0) return { port, speed };
    }
    return undefined;
  };

  const step = (at: number): void => {
    frame = undefined;
    const active = speedOf();
    let scrolled = false;
    if (active === undefined) previousFrame = undefined;
    else {
      const elapsed = previousFrame === undefined ? 16 : Math.min(at - previousFrame, 32);
      previousFrame = at;
      const before = active.port.scrollTop;
      active.port.scrollTo({ top: before + active.speed * elapsed, behavior: "instant" });
      scrolled = active.port.scrollTop !== before;
    }
    render();
    if (scrolled) schedule();
    else previousFrame = undefined;
  };

  const schedule = (): void => {
    if (frame === undefined) frame = window.requestAnimationFrame(step);
  };

  const begin = (): void => {
    if (ghost !== undefined || finished) return;
    window.clearTimeout(timer);
    holdPointer(holder, event.pointerId);
    bounds = source.getBoundingClientRect();
    scrollports = finger ? dragScrollports(source) : [];
    ghost = ghostOf(source);
    if (finger) ghost.setAttribute("data-lifted", "");
    host.append(ghost);
    height = ghost.getBoundingClientRect().height || bounds.height;
    source.classList.add("course-dragging");
    places.setAttribute("data-course-dragging", "");
    for (const element of places.querySelectorAll<HTMLElement>("[data-course-drop]"))
      if (element !== source && accepts(element.dataset.courseDrop!)) {
        element.setAttribute("data-course-accepts", "");
        marks.add(element);
      }
    if (finger) buzz(BUZZ_PICKED_MS);
    options.onLift?.();
    if (moved) options.onMove?.();
    source.dispatchEvent(new CustomEvent(CARRIED_EVENT, { bubbles: true }));
    render();
  };

  const move = (next: PointerEvent): void => {
    if (!owns(next)) return;
    point = { x: next.clientX, y: next.clientY };
    const travel = Math.hypot(point.x - origin.x, point.y - origin.y);
    const moving = movedEnough(travel, event.pointerType);
    if (ghost === undefined) {
      if (hold) {
        if (pressOutcome(travel, 0) === "scroll") finish();
        return;
      }
      if (!moving) return;
      moved = true;
      begin();
      schedule();
      return;
    }
    if (moving && !moved) {
      moved = true;
      options.onMove?.();
    }
    schedule();
  };
  const blockScroll = (touch: Event): void => {
    if (touch.cancelable && (!hold || ghost !== undefined)) touch.preventDefault();
  };
  const hush = (pressed: Event): void => pressed.preventDefault();
  const finish = (): void => {
    if (finished) return;
    finished = true;
    window.clearTimeout(timer);
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", release);
    window.removeEventListener("pointercancel", cancel);
    window.removeEventListener("pointerdown", second, true);
    window.removeEventListener("blur", finish);
    window.removeEventListener("keydown", escape);
    window.removeEventListener("resize", turned);
    window.removeEventListener("orientationchange", finish);
    window.removeEventListener("scroll", scrolled, true);
    window.removeEventListener("contextmenu", hush, true);
    document.removeEventListener("selectstart", hush, true);
    document.removeEventListener("visibilitychange", hidden);
    holder.removeEventListener("lostpointercapture", lost);
    holder.removeEventListener("touchmove", blockScroll);
    if (frame !== undefined) window.cancelAnimationFrame(frame);
    releasePointer(holder, event.pointerId);
    mark(null);
    for (const element of marks) element.removeAttribute("data-course-accepts");
    ghost?.remove();
    source.classList.remove("course-dragging");
    places.removeAttribute("data-course-dragging");
    if (ghost !== undefined) options.onEnd?.();
  };
  const abandon = (): void => {
    if (moved && !finished) swallowAfterRelease(owns);
    finish();
  };
  const cancel = (pointer: Event): void => {
    if (owns(pointer as PointerEvent)) finish();
  };
  const lost = (pointer: Event): void => {
    if (pointer.target === holder) cancel(pointer);
  };
  const second = (pointer: PointerEvent): void => {
    if (!owns(pointer)) abandon();
  };
  const release = (released: PointerEvent): void => {
    if (!owns(released)) return;
    point = { x: released.clientX, y: released.clientY };
    moved ||= ghost !== undefined && movedEnough(Math.hypot(point.x - origin.x, point.y - origin.y), event.pointerType);
    render();
    const carriedAway = ghost !== undefined && moved;
    const zone = carriedAway && meant !== own ? meant : undefined;
    finish();
    if (carriedAway) swallowClick();
    if (zone === undefined) return;
    if (finger) buzz(BUZZ_DROPPED_MS);
    onDrop(zone);
  };
  const escape = (key: KeyboardEvent): void => {
    if (key.key === "Escape") abandon();
  };
  const turned = (): void => {
    if (window.innerWidth !== width) abandon();
  };
  const scrolled = (scroll: Event): void => {
    if (ghost !== undefined) return schedule();
    if (hold && (scroll.target === document || (scroll.target instanceof Node && scroll.target.contains(source)))) finish();
  };
  const hidden = (): void => {
    if (document.visibilityState === "hidden") finish();
  };

  window.addEventListener("pointermove", move);
  window.addEventListener("pointerup", release);
  window.addEventListener("pointercancel", cancel);
  window.addEventListener("pointerdown", second, true);
  window.addEventListener("blur", finish);
  window.addEventListener("keydown", escape);
  window.addEventListener("resize", turned);
  window.addEventListener("orientationchange", finish);
  window.addEventListener("scroll", scrolled, true);
  document.addEventListener("selectstart", hush, true);
  document.addEventListener("visibilitychange", hidden);
  holder.addEventListener("lostpointercapture", lost);
  if (finger) {
    window.addEventListener("contextmenu", hush, true);
    holder.addEventListener("touchmove", blockScroll, { passive: false });
  }
  if (hold) timer = window.setTimeout(begin, PRESS_DELAY_MS);
  return finish;
}
