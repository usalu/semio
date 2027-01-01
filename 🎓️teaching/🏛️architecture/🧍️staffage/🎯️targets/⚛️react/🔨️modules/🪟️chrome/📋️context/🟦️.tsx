/** 📋️ Accessible contextual action surfaces for the archive and playground. */
import { useId, useLayoutEffect, useRef, useState, type ReactElement } from "react";
import { createPortal } from "react-dom";
import { SharedBorderRow } from "@semio-tech/ui-react/chrome";

type Point = { readonly x: number; readonly y: number };
type Size = { readonly width: number; readonly height: number };
export type ContextAction = { readonly label: string; readonly run: () => void; readonly unavailable?: string | undefined };
/** 📐️ Clamp a menu origin to the visible viewport. */
export function clampMenu(point: Point, menu: Size, viewport: Size): Point {
  return { x: Math.max(4, Math.min(point.x, viewport.width - menu.width - 4)), y: Math.max(4, Math.min(point.y, viewport.height - menu.height - 4)) };
}
/** 🎯️ The lower left corner of a keyboard or button target. */
export function targetAnchor(target: Element): Point {
  const box = target.getBoundingClientRect();
  return { x: box.left, y: box.bottom };
}
/** 📋️ A viewport-clamped menu with keyboard navigation and outside dismissal. */
export function ContextActions({ id, label, anchor, trigger, actions, close }: { readonly id?: string; readonly label: string; readonly anchor: Point; readonly trigger?: HTMLElement; readonly actions: readonly ContextAction[]; readonly close: (restore: boolean) => void }): ReactElement {
  const descriptions = useId();
  const menu = useRef<HTMLDivElement>(null);
  const closeRef = useRef(close);
  closeRef.current = close;
  const [position, setPosition] = useState(anchor);
  useLayoutEffect(() => {
    const update = () => { const rect = menu.current?.getBoundingClientRect(); if (rect) setPosition(clampMenu(trigger ? targetAnchor(trigger) : anchor, rect, { width: window.innerWidth, height: window.innerHeight })); };
    update();
    menu.current?.querySelector<HTMLButtonElement>("button")?.focus();
    const outside = (event: PointerEvent) => { if (!menu.current?.contains(event.target as Node) && !trigger?.contains(event.target as Node)) closeRef.current(false); };
    document.addEventListener("pointerdown", outside);
    window.addEventListener("resize", update);
    window.addEventListener("scroll", update, true);
    return () => { document.removeEventListener("pointerdown", outside); window.removeEventListener("resize", update); window.removeEventListener("scroll", update, true); };
  }, [anchor.x, anchor.y, trigger]);
  return createPortal(<SharedBorderRow id={id} ref={menu} orientation="vertical" role="menu" aria-label={label} className="fixed z-[40000] overflow-auto bg-background shadow-lg" style={{ left: position.x, top: position.y, maxWidth: "calc(100vw - 8px)", maxHeight: "calc(100vh - 8px)" }} onBlur={(event) => { if (!event.currentTarget.contains(event.relatedTarget)) closeRef.current(false); }} onKeyDown={(event) => {
    const buttons = Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>("button"));
    const index = buttons.indexOf(document.activeElement as HTMLButtonElement);
    if (event.key === "Escape") { event.preventDefault(); closeRef.current(true); }
    else if (["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) { event.preventDefault(); const next = event.key === "Home" ? 0 : event.key === "End" ? buttons.length - 1 : (index + (event.key === "ArrowDown" ? 1 : buttons.length - 1)) % buttons.length; buttons[next]?.focus(); }
  }}>{actions.map((action, index) => <button key={action.label} type="button" role="menuitem" data-shared-border-cell="" aria-label={action.unavailable ? action.label : undefined} aria-describedby={action.unavailable ? `${descriptions}-${index}` : undefined} aria-disabled={action.unavailable ? true : undefined} className={`min-h-11 px-3 py-2 text-left focus-visible:outline-2 ${action.unavailable ? "cursor-not-allowed text-muted-foreground" : "hover:bg-current/10"}`}
    onPointerDown={(event) => event.currentTarget.focus({ preventScroll: true })}
    onMouseDown={(event) => event.preventDefault()}
    onClick={() => { if (!action.unavailable) { action.run(); closeRef.current(trigger !== undefined); } }}>
    {action.label}{action.unavailable ? <span id={`${descriptions}-${index}`} className="block max-w-64 text-xs text-muted-foreground">{action.unavailable}</span> : null}
  </button>)}</SharedBorderRow>, document.body);
}
