/** ♿️ The accessible door to a surface: one tab stop, its window name, a visible focus line.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; {@link ../🖼️surface-views/🟦️.tsx | SurfaceView} wraps every host in it.
 */

import { useLayoutEffect, useRef, useState, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { type UiNodeRecord } from "@semio-tech/framework";
import { sharedBorderlessBoxProps } from "@semio-tech/ui-react";
import { accessibilityAriaProps } from "../📐️layout-accessibility/🟦️.tsx";
import { dispatchTrigger } from "../⚡️action-dispatch/🟦️.tsx";
import { type UiInterpreterContext } from "../🧷️interpreter-context/🟦️.ts";
import { SurfaceNameContext } from "../🏷️surface-name/🟦️.ts";
import { surfaceContentLayout } from "../🖼️surface-views/content-layout";

const SURFACE_DRAWING_KINDS: ReadonlySet<string> = new Set(["canvas-2d", "world-3d", "node-graph", "board-2d", "paint-2d", "tiled-map", "ink-canvas"]);
const SURFACE_TAB_STOPS = '[tabindex]:not([tabindex="-1"]), button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), a[href], [contenteditable]:not([contenteditable="false"])';
const SURFACE_ACTIVATION_TARGETS = '[data-drawing-surface], canvas, [role="application"]';

/** 🎯️ Whether the mounted host brings the focus itself. A surface that activates needs the host's drawing element to be that focus. */
function surfaceHostOwnsFocus(shell: HTMLElement, activates: boolean): boolean {
  if (shell.querySelector(SURFACE_TAB_STOPS) === null) return false;
  return !activates || Array.from(shell.querySelectorAll(SURFACE_ACTIVATION_TARGETS)).some((element) => element.matches(SURFACE_TAB_STOPS));
}

/**
 * ♿️ A scene host paints into an opaque `<canvas>` or builds its own controls, so the node's `AccessibilitySpec` lands here.
 *
 * The shell is a tab stop only while the host has none of its own; once the host mounts one, the shell steps back and passes its focus on.
 * A drawing surface is `role="application"` (the host handles arrows and Enter itself); every other surface keeps browse and table navigation.
 *
 * @see ../../../../../../../🔨️modules/🖱️ui/🧬️contract/♿️accessibility/🦀️.rs
 */
export function SurfaceAccessibilityShell({ record, context, children }: { readonly record: UiNodeRecord; readonly context: UiInterpreterContext; readonly children: ReactNode }) {
  const { props: aria, describedBy } = accessibilityAriaProps(record.accessibility, `node-${record.id}`);
  const kind = record.component.type === "surface" ? record.component.kind : undefined;
  const activates = !record.disabled && (record.bindings ?? []).some((binding) => binding.trigger === "activate");
  const shellRef = useRef<HTMLDivElement>(null);
  const [hostOwnsFocus, setHostOwnsFocus] = useState(false);
  const focused = useRef<Element | null>(null);
  const previousSurface = useRef({ id: record.id, key: record.key, kind });
  useLayoutEffect(() => {
    const shell = shellRef.current;
    if (!shell) return undefined;
    const previous = previousSurface.current;
    previousSurface.current = { id: record.id, key: record.key, kind };
    const active = shell.ownerDocument.activeElement;
    if (previous.id === record.id && previous.key === record.key && previous.kind !== kind && focused.current && !focused.current.isConnected && (active === shell.ownerDocument.body || active === null) && !record.disabled) {
      const target = Array.from(shell.querySelectorAll<HTMLElement>(SURFACE_ACTIVATION_TARGETS)).find((element) => element.matches(SURFACE_TAB_STOPS));
      if (target) target.focus({ preventScroll: true });
      else { shell.tabIndex = 0; shell.focus({ preventScroll: true }); }
    }
    return undefined;
  }, [kind, record.id, record.key, record.disabled]);
  useLayoutEffect(() => {
    const shell = shellRef.current;
    if (shell === null) return undefined;
    const settle = () => {
      const owns = surfaceHostOwnsFocus(shell, activates);
      if (owns && shell.ownerDocument.activeElement === shell) shell.querySelector<HTMLElement>(SURFACE_TAB_STOPS)?.focus({ preventScroll: true });
      setHostOwnsFocus(owns);
    };
    settle();
    const observer = new MutationObserver(settle);
    observer.observe(shell, { subtree: true, childList: true, attributes: true, attributeFilter: ["tabindex", "disabled", "contenteditable", "href", "data-drawing-surface"] });
    return () => observer.disconnect();
  }, [activates]);
  return (
    <div
      ref={shellRef}
      data-ui-node-id={record.id}
      data-ui-node-key={record.key}
      data-ui-surface-shell=""
      data-surface-focus={hostOwnsFocus ? undefined : ""}
      data-window-content-layout={kind === undefined ? undefined : surfaceContentLayout(kind)}
      role={kind !== undefined && SURFACE_DRAWING_KINDS.has(kind) ? "application" : "group"}
      tabIndex={hostOwnsFocus ? undefined : record.disabled ? -1 : 0}
      aria-disabled={record.disabled || undefined}
      aria-busy={record.activity === "loading" || record.activity === "waiting" || undefined}
      {...sharedBorderlessBoxProps} className="relative h-full min-h-0 w-full min-w-0 outline-none"
      onFocusCapture={(event) => { focused.current = event.target as Element; }}
      onBlurCapture={(event) => {
        const element = event.target as Element;
        if (event.relatedTarget && !event.currentTarget.contains(event.relatedTarget as Node)) focused.current = null;
        else if (!event.relatedTarget) queueMicrotask(() => { if (element.isConnected && focused.current === element) focused.current = null; });
      }}
      onKeyDown={
        activates
          ? (event) => {
              if (event.defaultPrevented || (event.key !== "Enter" && event.key !== " ")) return;
              const target = event.target as Element;
              if (target !== event.currentTarget && !target.matches(SURFACE_ACTIVATION_TARGETS)) return;
              event.preventDefault();
              dispatchTrigger(context, record, "activate");
            }
          : undefined
      }
      {...aria}
    >
      {describedBy}
      <SurfaceNameContext.Provider value={typeof record.accessibility?.label === "string" ? record.accessibility.label : undefined}>{children}</SurfaceNameContext.Provider>
    </div>
  );
}
