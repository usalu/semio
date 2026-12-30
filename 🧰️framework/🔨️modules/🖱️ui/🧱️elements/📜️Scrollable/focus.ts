import { reactHostPort } from "../🔌️Ports/⚛️react/🟦️.ts";

function displacement(start: number, end: number, low: number, high: number): number {
  if (high <= low || (start <= low && end >= high)) return 0;
  if (start < low) return Math.floor(start - low);
  if (end > high) return Math.ceil(end - high);
  return 0;
}

function padding(value: string, extent: number) {
  const size = Number.parseFloat(value) || 0;
  return value.endsWith("%") ? size * extent / 100 : size;
}

/** 🔎️ Reveal one descendant, focused or merely current, within this viewport without scrolling another editor. */
export function revealScrollTarget(view: HTMLElement, target: Element) {
  if (target === view || !view.contains(target) || target.closest("[data-scroll-band]")?.parentElement === view) return;
  const { clientWidth, clientHeight } = view;
  if (!clientWidth || !clientHeight) return;
  const x = view.scrollWidth > clientWidth;
  const y = view.scrollHeight > clientHeight;
  if (!x && !y) return;
  const style = getComputedStyle(view);
  const bounds = view.getBoundingClientRect();
  const item = target.getBoundingClientRect();
  const left = bounds.left + view.clientLeft;
  const top = bounds.top + view.clientTop;
  const dx = x && /^(auto|scroll)$/.test(style.overflowX) ? displacement(item.left, item.right, left + padding(style.scrollPaddingLeft, clientWidth), left + clientWidth - padding(style.scrollPaddingRight, clientWidth)) : 0;
  const dy = y && /^(auto|scroll)$/.test(style.overflowY) ? displacement(item.top, item.bottom, top + padding(style.scrollPaddingTop, clientHeight), top + clientHeight - padding(style.scrollPaddingBottom, clientHeight)) : 0;
  if (dx) view.scrollLeft += dx;
  if (dy) view.scrollTop += dy;
}

/** 🎯 Reveal the focused descendant within this viewport. */
export function revealScrollFocus(view: HTMLElement) {
  const target = view.ownerDocument.activeElement;
  if (target) revealScrollTarget(view, target);
}

/** 📐 Follow pane resizing only while a control inside the viewport has focus. */
export function useScrollFocus(ref: { readonly current: HTMLElement | null }, enabled = true) {
  reactHostPort.useLayoutEffect(() => {
    const view = ref.current;
    if (!view || !enabled) return;
    const reveal = () => revealScrollFocus(view);
    const observer = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(reveal);
    const enter = () => {
      observer?.observe(view);
      reveal();
    };
    const leave = () => observer?.disconnect();
    view.addEventListener("focusin", enter);
    view.addEventListener("focusout", leave);
    if (view.contains(view.ownerDocument.activeElement)) enter();
    return () => {
      leave();
      view.removeEventListener("focusin", enter);
      view.removeEventListener("focusout", leave);
    };
  }, [ref, enabled]);
}

/** ⌨️ Keep a fixed viewport reachable as its rows expand, fold or get replaced. */
export function useOverflowTabStop(ref: { readonly current: HTMLElement | null }, axis: "horizontal" | "vertical" | "both", tabIndex?: number, mountKey: string | boolean = "div") {
  reactHostPort.useLayoutEffect(() => {
    const view = ref.current;
    if (!view || tabIndex !== undefined) return;
    const update = () => {
      const overflow = (axis !== "horizontal" && view.scrollHeight > view.clientHeight) || (axis !== "vertical" && view.scrollWidth > view.clientWidth);
      if (overflow && view.tabIndex !== 0) view.tabIndex = 0;
      else if (!overflow && view.hasAttribute("tabindex")) view.removeAttribute("tabindex");
    };
    const resize = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(update);
    const content = view.querySelector(':scope > [data-slot="scroll-area-viewport"]') ?? view;
    const observe = () => {
      resize?.disconnect();
      resize?.observe(view);
      if (content !== view) resize?.observe(content);
      if (content === view || axis !== "vertical") for (const child of content.children) resize?.observe(child);
      update();
    };
    const mutations = typeof MutationObserver === "undefined" ? undefined : new MutationObserver(observe);
    mutations?.observe(content, { childList: true });
    observe();
    return () => {
      mutations?.disconnect();
      resize?.disconnect();
    };
  }, [ref, axis, tabIndex, mountKey]);
}
