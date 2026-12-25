/** 🫥️ The navbar and the footer of a phone give their room to the content: they slide away while the learner scrolls down and come back while they scroll up, at the top, when a bar is needed (focus that no pointer put inside it, a menu opened from it, a band note under it, a connection that needs attention) and on every other screen. The client's root says which as `data-bars="shown"` or `"hidden"`; the styles move the bars with transforms only.
 *
 * @see ../../../../../../🧫️fixtures/🫥️bars/🔣️.json — the decision as language-neutral vectors
 * @see https://developer.mozilla.org/en-US/docs/Web/CSS/env — the safe areas the content keeps clear of while the bars are away
 */

import { relevantMutation } from "../../🪟️chrome/📏️scrollport/🟦️.ts";

/** 📱️ A phone layout: a narrow window, or a short one a finger is used on (a phone held sideways). */
export const PHONE_LAYOUT_QUERY = "(max-width: 767px), (pointer: coarse) and (max-height: 499px) and (max-width: 1023px)";

/** 🧠️ What the decision remembers: whether the bars are away, where the followed scroller last was and how far it has travelled in one direction since. */
export interface BarsState {
  readonly hidden: boolean;
  readonly top: number | undefined;
  readonly travel: number;
}

/** 📍️ One look at the followed scroller: its position and how far it can scroll, whether the learner scrolls it (and not the client), whether something is being dragged (edge scrolling) and whether something holds the bars in place. */
export interface BarsSample {
  readonly top: number;
  readonly room: number;
  readonly user: boolean;
  readonly dragging: boolean;
  readonly held: boolean;
}

/** 🌱️ Bars shown, no scroller followed yet. */
export const BARS_SHOWN: BarsState = Object.freeze({ hidden: false, top: undefined, travel: 0 });

/** 📏️ How far one way the learner scrolls before the bars go and come back, the zone at the top in which they always show, and the least a scroller must be able to scroll for them to go at all, in CSS pixels. */
export const BARS_TRAVEL = Object.freeze({ hide: 24, show: 12, top: 8, room: 96 });

/** 🧭️ The next {@link BarsState} after `sample`. Held bars, content that barely scrolls and the top always show them; a position beyond either end (the rubber band) counts as that end; scrolling the client or a drag causes only moves the reference; else travel in one direction adds up and, past its threshold, hides (down) or shows (up), so jitter never does. */
export function barsAfter(state: BarsState, sample: BarsSample): BarsState {
  const room = Math.max(0, sample.room);
  const top = Math.min(room, Math.max(0, sample.top));
  if (sample.held || room <= BARS_TRAVEL.room || top <= BARS_TRAVEL.top) return { hidden: false, top, travel: 0 };
  if (!sample.user || sample.dragging || state.top === undefined) return { hidden: state.hidden, top, travel: 0 };
  const step = top - state.top;
  const travel = step === 0 ? state.travel : Math.sign(step) === Math.sign(state.travel) ? state.travel + step : step;
  if (travel >= BARS_TRAVEL.hide) return { hidden: true, top, travel: 0 };
  if (travel <= -BARS_TRAVEL.show) return { hidden: false, top, travel: 0 };
  return { hidden: state.hidden, top, travel };
}

/** 🎛️ The bars of one client root: `reveal` shows them for a reason the scrolling does not know, `close` stops listening and leaves them shown. */
export interface BarsBinding {
  readonly reveal: () => void;
  readonly close: () => void;
}

const INPUT_MS = 350;
const MOMENTUM_GAP_MS = 150;
const PRESS_FOCUS_MS = 1000;
const SCROLL_KEYS = new Set(["ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End", " "]);

/** 🔗️ Follows the page scrollers of `app` (its direct `header` and `footer` are the bars) and writes `data-bars` on it. Only scrollers at least half as tall as the client are followed. A scroll counts as the learner's while it follows a swipe, a wheel, a scroll key or a dragged scroll thumb, momentum included; the next press or screen change ends that, so what the client scrolls after a tap is not theirs; outside {@link PHONE_LAYOUT_QUERY} the bars always show. */
export function bindBars(app: HTMLElement): BarsBinding {
  const view = app.ownerDocument.defaultView!;
  const phone = view.matchMedia?.(PHONE_LAYOUT_QUERY);
  const bars = (): HTMLElement[] => [...app.querySelectorAll<HTMLElement>(":scope > header, :scope > footer")];
  const places = new WeakMap<Element, BarsState>();
  let hidden = false;
  let userUntil = 0;
  let pressed = Number.NEGATIVE_INFINITY;
  let announced = false;
  const publish = (next: boolean): void => {
    hidden = next;
    const value = next ? "hidden" : "shown";
    if (app.getAttribute("data-bars") !== value) app.setAttribute("data-bars", value);
  };
  const held = (): boolean => phone?.matches !== true
    || app.querySelector(":scope > main > .course-alert, :scope > main .course-home > :is(.course-alert, .course-home-status)") !== null
    || bars().some((bar) => bar.querySelector('[aria-expanded="true"], details[open]') !== null || (announced && bar.contains(app.ownerDocument.activeElement)));
  const reveal = (): void => {
    userUntil = 0;
    publish(false);
  };
  const settle = (): void => {
    if (held()) reveal();
  };
  const scrolled = (event: Event): void => {
    const port = event.target;
    if (!(port instanceof view.HTMLElement) || port.clientHeight < app.clientHeight / 2 || port.scrollHeight <= port.clientHeight) return;
    const now = view.performance.now();
    const user = now <= userUntil;
    if (user) userUntil = Math.max(userUntil, now + MOMENTUM_GAP_MS);
    const before = places.get(port) ?? BARS_SHOWN;
    const after = barsAfter({ ...before, hidden }, { top: port.scrollTop, room: port.scrollHeight - port.clientHeight, user, dragging: app.querySelector("[data-course-dragging]") !== null, held: held() });
    places.set(port, after);
    publish(after.hidden);
  };
  const intent = (): void => {
    userUntil = view.performance.now() + INPUT_MS;
  };
  const key = (event: KeyboardEvent): void => {
    pressed = Number.NEGATIVE_INFINITY;
    if (SCROLL_KEYS.has(event.key)) intent();
  };
  const press = (event: Event): void => {
    pressed = view.performance.now();
    userUntil = 0;
    if (event.target instanceof view.Element && event.target.closest("[data-course-scroll-thumb]") !== null) userUntil = Number.POSITIVE_INFINITY;
  };
  const focused = (): void => {
    announced = view.performance.now() - pressed > PRESS_FOCUS_MS;
    settle();
  };
  const lift = (): void => {
    if (userUntil === Number.POSITIVE_INFINITY) intent();
  };
  let width = view.innerWidth;
  const turned = (): void => {
    if (view.innerWidth === width) return;
    width = view.innerWidth;
    reveal();
  };
  const menus = new view.MutationObserver(settle);
  for (const bar of bars()) menus.observe(bar, { subtree: true, attributes: true, attributeFilter: ["aria-expanded", "open"] });
  const notes = new view.MutationObserver((records) => {
    if (records.some(relevantMutation)) settle();
  });
  for (const main of app.querySelectorAll(":scope > main")) notes.observe(main, { childList: true, subtree: true });
  const passive = { capture: true, passive: true } as const;
  app.addEventListener("scroll", scrolled, passive);
  app.addEventListener("touchmove", intent, passive);
  app.addEventListener("wheel", intent, passive);
  app.ownerDocument.addEventListener("pointerdown", press, passive);
  app.ownerDocument.addEventListener("keydown", key, true);
  app.addEventListener("focusin", focused);
  view.addEventListener("pointerup", lift, passive);
  view.addEventListener("pointercancel", lift, passive);
  view.addEventListener("resize", turned);
  publish(false);
  return {
    reveal,
    close: () => {
      menus.disconnect();
      notes.disconnect();
      app.removeEventListener("scroll", scrolled, passive);
      app.removeEventListener("touchmove", intent, passive);
      app.removeEventListener("wheel", intent, passive);
      app.ownerDocument.removeEventListener("pointerdown", press, passive);
      app.ownerDocument.removeEventListener("keydown", key, true);
      app.removeEventListener("focusin", focused);
      view.removeEventListener("pointerup", lift, passive);
      view.removeEventListener("pointercancel", lift, passive);
      view.removeEventListener("resize", turned);
      publish(false);
    },
  };
}
