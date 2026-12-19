// #region Header
// framework/ui/elements/💡️ChromeControlHint/component.tsx
// 2026 Ueli Saluz <ueli@semio-tech.com>
// Licensed under LGPL-3.0-or-later.
// #endregion Header

// #region 🔌️Adapters
import * as React from "react";
import { createPortal } from "react-dom";
import { cn } from "../../🔨️modules/🏷️class-name-composition/🟦️.ts";
import { glassClass } from "../../🔨️modules/🌈️surface-presentation/🟦️.ts";
import { useFlow } from "../../🔨️modules/🧭️flow-direction-context/🟦️.tsx";
import { useControlAccessibleLabel, useControlTooltipText } from "../🏷️Label/🟦️.tsx";
import { useShellFloatingSurfaceHost } from "../🐚️ShellScope/🟦️.tsx";
import { SurfaceScope } from "../🌈️Surface/🟦️.tsx";
import { resolvePopoverPlacement } from "../🗨️Popover/📍️placement/🟦️.ts";
// #endregion 🔌️Adapters

// #region 💡️ChromeControlHint
/** ⏱️ Hover delay before a chrome control tooltip opens — matches dissolved Radix provider default. */
export const CHROME_CONTROL_TOOLTIP_DELAY_MS = 400;

const chromeControlTooltipSurfaceClass = cn(
  "pointer-events-none fixed z-menu w-max max-w-sm p-single text-xs text-balance text-popover-foreground",
  glassClass,
);

/** 🏷️ Glass menu-tier hover tooltip for chrome controls (outer wrapper avoids Radix-style ref merge loops). */
export function ChromeControlHint({ id, text, always = false, children }: { readonly id?: string; readonly text?: string; readonly always?: boolean; readonly children: React.ReactElement }): React.ReactNode {
  const accessibleLabel = useControlAccessibleLabel(id, text);
  const tooltipText = useControlTooltipText(id, text, { always });
  const flow = useFlow();
  const floatingHost = useShellFloatingSurfaceHost();
  const tooltipId = React.useId().replace(/[^A-Za-z0-9_-]/g, "");
  const triggerRef = React.useRef<HTMLSpanElement>(null);
  const contentRef = React.useRef<HTMLDivElement>(null);
  const [open, setOpen] = React.useState(false);
  const [placement, setPlacement] = React.useState<{ left: number; top: number; transformOrigin: string } | null>(null);
  const openTimerRef = React.useRef<ReturnType<typeof setTimeout> | null>(null);

  const clearOpenTimer = React.useCallback(() => {
    if (openTimerRef.current !== null) {
      clearTimeout(openTimerRef.current);
      openTimerRef.current = null;
    }
  }, []);

  const scheduleOpen = React.useCallback(() => {
    if (!tooltipText) return;
    clearOpenTimer();
    openTimerRef.current = setTimeout(() => setOpen(true), CHROME_CONTROL_TOOLTIP_DELAY_MS);
  }, [clearOpenTimer, tooltipText]);

  const close = React.useCallback(() => {
    clearOpenTimer();
    setOpen(false);
  }, [clearOpenTimer]);

  React.useLayoutEffect(() => {
    if (!open || !tooltipText) {
      setPlacement(null);
      return;
    }
    const trigger = triggerRef.current;
    const content = contentRef.current;
    if (!trigger || !content) return;
    const anchor = trigger.getBoundingClientRect();
    const measured = content.getBoundingClientRect();
    const resolved = resolvePopoverPlacement(anchor, measured, { width: window.innerWidth, height: window.innerHeight }, "top", "center", 8, 0, 8, flow.inline === "rtl", true);
    setPlacement({ left: resolved.left, top: resolved.top, transformOrigin: resolved.transformOrigin });
  }, [flow.inline, open, tooltipText]);

  React.useEffect(() => () => clearOpenTimer(), [clearOpenTimer]);

  if (!React.isValidElement(children)) return children;
  if (!accessibleLabel && !tooltipText) return children;

  const childProps = children.props as { readonly title?: string; readonly "aria-label"?: string; readonly "aria-describedby"?: string };
  const describedBy = open && tooltipText ? tooltipId : childProps["aria-describedby"];
  const hintedChild = React.cloneElement(children, {
    title: tooltipText ? undefined : childProps.title,
    "aria-label": childProps["aria-label"] ?? accessibleLabel,
    "aria-describedby": describedBy,
  } as Record<string, unknown>);

  const portalTarget = floatingHost;
  const tooltipPortal =
    open && tooltipText && portalTarget
      ? createPortal(
          <div
            ref={contentRef}
            id={tooltipId}
            role="tooltip"
            data-slot="tooltip-content"
            data-level="menu"
            data-glass-chip=""
            dir={flow.inline === "rtl" ? "rtl" : undefined}
            className={chromeControlTooltipSurfaceClass}
            style={
              placement
                ? { left: placement.left, top: placement.top, transformOrigin: placement.transformOrigin, visibility: "visible" }
                : { left: 0, top: 0, visibility: "hidden" }
            }
          >
            <SurfaceScope level="menu" fill="glass">
              {tooltipText}
            </SurfaceScope>
          </div>,
          portalTarget,
        )
      : null;

  return (
    <>
      <span
        ref={triggerRef}
        data-slot="chrome-control-hint"
        className="inline-flex max-w-full"
        onPointerEnter={scheduleOpen}
        onPointerLeave={close}
        onPointerCancel={close}
        onFocusCapture={scheduleOpen}
        onBlurCapture={close}
      >
        {hintedChild}
      </span>
      {tooltipPortal}
    </>
  );
}
// #endregion 💡️ChromeControlHint

// #region 💬️DisabledReasonHint
/** 💬️ Why a disabled action cannot run, as ONE element with `id`: always the action's description (the caller names `id` in
 * the action's `aria-describedby`), and visible text anchored to the action while it is hovered (after
 * {@link CHROME_CONTROL_TOOLTIP_DELAY_MS}), keyboard-focused or pressed (click, tap, Enter, Space) — until a hovering pointer leaves,
 * focus moves away, Escape, or a press lands elsewhere. Conformance case `💬️row-semantics` (`revealReason`), the same hint
 * the wgpu renderer paints. A caller wraps its action ALWAYS and passes `reason: undefined` while the action can run: the
 * wrapper then holds no reason element, and the action keeps its element — and the focus on it — when it becomes refused
 * or runnable again (a focused Edit that its own press made refused says why at once, instead of being remounted). `bare` attaches
 * the hint to the child itself instead of a wrapper `span`, so a framed control stays a direct child of its shared-border cells owner. */
export function DisabledReasonHint({ id, reason, children, bare = false }: { readonly id: string; readonly reason: string | undefined; readonly children: React.ReactElement<Record<string, unknown>>; readonly bare?: boolean }): React.ReactNode {
  const flow = useFlow();
  const floatingHost = useShellFloatingSurfaceHost();
  const triggerRef = React.useRef<HTMLSpanElement>(null);
  const contentRef = React.useRef<HTMLSpanElement>(null);
  const [revealed, setRevealed] = React.useState(false);
  const [placement, setPlacement] = React.useState<{ left: number; top: number; transformOrigin: string } | null>(null);
  const timerRef = React.useRef<ReturnType<typeof setTimeout> | null>(null);
  const clearTimer = React.useCallback(() => {
    if (timerRef.current !== null) clearTimeout(timerRef.current);
    timerRef.current = null;
  }, []);
  const reveal = React.useCallback(() => {
    clearTimer();
    setRevealed(true);
  }, [clearTimer]);
  const conceal = React.useCallback(() => {
    clearTimer();
    setRevealed(false);
  }, [clearTimer]);
  const revealAfterDelay = React.useCallback(() => {
    clearTimer();
    timerRef.current = setTimeout(() => setRevealed(true), CHROME_CONTROL_TOOLTIP_DELAY_MS);
  }, [clearTimer]);

  React.useEffect(() => clearTimer, [clearTimer]);
  React.useEffect(() => {
    if (!revealed) return;
    const pressElsewhere = (event: PointerEvent) => {
      if (!triggerRef.current?.contains(event.target as Node | null)) conceal();
    };
    document.addEventListener("pointerdown", pressElsewhere, true);
    return () => document.removeEventListener("pointerdown", pressElsewhere, true);
  }, [conceal, revealed]);
  React.useLayoutEffect(() => {
    const trigger = triggerRef.current;
    const content = contentRef.current;
    if (!revealed || !trigger || !content) {
      setPlacement(null);
      return;
    }
    const resolved = resolvePopoverPlacement(trigger.getBoundingClientRect(), content.getBoundingClientRect(), { width: window.innerWidth, height: window.innerHeight }, "top", "center", 8, 0, 8, flow.inline === "rtl", true);
    setPlacement({ left: resolved.left, top: resolved.top, transformOrigin: resolved.transformOrigin });
  }, [flow.inline, revealed, reason]);

  const shown = revealed && reason !== undefined && floatingHost !== null;
  const triggerHandlers = {
    onPointerEnter: (event: React.PointerEvent) => (event.pointerType === "touch" ? undefined : revealAfterDelay()),
    onPointerLeave: (event: React.PointerEvent) => (event.pointerType === "touch" ? undefined : conceal()),
    onFocusCapture: reveal,
    onBlurCapture: conceal,
    onClickCapture: reveal,
    onKeyDownCapture: (event: React.KeyboardEvent) => (event.key === "Escape" ? conceal() : undefined),
  };
  const childRef = children.props.ref as React.Ref<HTMLElement> | undefined;
  const bareTrigger = bare
    ? React.cloneElement(children, {
        ...triggerHandlers,
        ref: (node: HTMLElement | null) => {
          (triggerRef as React.MutableRefObject<HTMLElement | null>).current = node;
          if (typeof childRef === "function") childRef(node);
          else if (childRef) (childRef as React.MutableRefObject<HTMLElement | null>).current = node;
        },
      })
    : null;
  return (
    <>
      {bareTrigger ?? (
        <span ref={triggerRef} data-slot="disabled-reason-hint" className="inline-flex max-w-full" {...triggerHandlers}>
          {children}
        </span>
      )}
      {reason === undefined ? null : shown ? (
        createPortal(
          <span
            ref={contentRef}
            id={id}
            role="tooltip"
            data-slot="row-action-reason"
            data-revealed=""
            data-level="menu"
            data-glass-chip=""
            dir={flow.inline === "rtl" ? "rtl" : undefined}
            className={chromeControlTooltipSurfaceClass}
            style={placement ? { left: placement.left, top: placement.top, transformOrigin: placement.transformOrigin, visibility: "visible" } : { left: 0, top: 0, visibility: "hidden" }}
          >
            <SurfaceScope level="menu" fill="glass">
              {reason}
            </SurfaceScope>
          </span>,
          floatingHost,
        )
      ) : (
        <span id={id} data-slot="row-action-reason" className="sr-only">
          {reason}
        </span>
      )}
    </>
  );
}
// #endregion 💬️DisabledReasonHint
