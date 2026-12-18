import type { IntroductionStepDefinition } from "@semio-tech/framework-onboarding/declaration";
import * as React from "react";
import { elementIdSelector } from "@semio-tech/ui/elements/ElementId";
import { useLabel } from "@semio-tech/ui/elements/Label";
import { useControlKeybinding } from "@semio-tech/ui/modules/control-keybinding-context";
import { useShellScopeOptional, useIsActiveShellRoot, NULL_SHELL_ROOT_REF } from "@semio-tech/ui/elements/ShellScope";
import { useUiTerminology, resolveUiLocalizedText } from "@semio-tech/ui/modules/ui-terminology";
import { requireShellLocale, uiI18n } from "@semio-tech/ui/i18n";
import { cn } from "@semio-tech/ui/modules/class-name-composition";
import { Scrollable } from "@semio-tech/ui/elements/Scrollable";
import { veilClass } from "@semio-tech/ui/modules/surface-presentation";
import { INTRODUCTION_COACHMARK, introductionSheetScrollDelta, introductionSpotlightRect, placeIntroductionCoachmark, splitIntroductionBodyParagraphs, useIntroductionAnchorRect, useIntroductionElevation, type IntroductionCoachmarkPlacement, type IntroductionRect } from "../../📐️introduction-geometry/🟦️.ts";
import type { UIIntroductionProps } from "../🟦️.tsx";

/** 💬️ Options of the coachmark presentation. `chromeSelectors` name the elements that bound the free viewport (`top`: a bar along the top edge, `bottom`: a bar along the bottom edge a phone sheet stays above); `formatProgress` words "step n of m"; `widthRem` is the bubble width on wide screens. */
export type IntroductionCoachmarkOptions = {
  readonly chromeSelectors?: { readonly top?: string; readonly bottom?: string };
  readonly formatProgress?: (current: number, total: number) => string;
  readonly widthRem?: number;
};

const FOCUSABLE = "a[href], button:not([disabled]), input:not([disabled]):not([type='hidden']), select:not([disabled]), textarea:not([disabled]), summary, [tabindex]:not([tabindex='-1'])";
const HEADING = "h1, h2, h3, [data-slot$='title']";
const INTERACTIVE_TARGET = /^(A|BUTTON|INPUT|SELECT|TEXTAREA|SUMMARY)$/u;
const EMPTY = { top: 0, bottom: 0 } as const;

const rectOf = (element: Element): IntroductionRect => {
  const box = (element instanceof HTMLInputElement ? (element.labels?.[0] ?? element) : element).getBoundingClientRect();
  return { top: box.top, left: box.left, width: box.width, height: box.height };
};

function insetsOf(selectors: IntroductionCoachmarkOptions["chromeSelectors"], viewport: { readonly width: number; readonly height: number }): { readonly top: number; readonly bottom: number } {
  if (selectors === undefined) return EMPTY;
  const bar = (selector: string | undefined): DOMRect | null => (selector === undefined ? null : document.querySelector(selector)?.getBoundingClientRect() ?? null);
  const top = bar(selectors.top);
  const bottom = bar(selectors.bottom);
  return { top: top === null ? 0 : Math.max(0, top.bottom), bottom: bottom === null ? 0 : Math.max(0, viewport.height - bottom.top) };
}

type Surveyed = { readonly placement: IntroductionCoachmarkPlacement; readonly spotlight: IntroductionRect | null };

/** 💬️ The step's anchored explanation as a coachmark: a raised card beside its target with a pointer on wide screens, a bottom sheet above the footer on phones (the page is scrolled so the target stays visible above it), a centred card or full sheet for a step without a target. It never lies over the target or any control of it ({@link placeIntroductionCoachmark}); the veil dims the rest and never ends the tour by a click. */
export const IntroductionCoachmark: React.FC<UIIntroductionProps & IntroductionCoachmarkOptions> = ({ introduction, stepIndex, onStepIndexChange, onDismiss, chromeSelectors, formatProgress, widthRem = 32 }) => {
  const { terminology } = useUiTerminology();
  const shell = useShellScopeOptional();
  const locale = requireShellLocale(shell?.i18n.resolvedLanguage ?? uiI18n.resolvedLanguage);
  const step: IntroductionStepDefinition | undefined = introduction.steps[stepIndex];
  const selector = step?.introduce ? elementIdSelector(step.introduce) : null;
  const anchored = useIntroductionAnchorRect(selector);
  const elevated = useIntroductionElevation(React.useMemo(() => [...(step?.introduce ? [step.introduce] : []), ...(step?.show ?? [])], [step]));
  const shellActive = useIsActiveShellRoot(shell?.rootRef ?? NULL_SHELL_ROOT_REF);
  const boxRef = React.useRef<HTMLDivElement>(null);
  const bodyRef = React.useRef<HTMLDivElement>(null);
  const titleRef = React.useRef<HTMLHeadingElement>(null);
  const [tick, setTick] = React.useState(0);
  const [surveyed, setSurveyed] = React.useState<Surveyed | null>(null);
  const reserved = React.useRef<Reserved | null>(null);
  const titleId = React.useId();
  const bodyId = React.useId();
  const skipLabel = useLabel("introduction.skip");
  const backLabel = useLabel("introduction.back");
  const nextLabel = useLabel("introduction.next");
  const doneLabel = useLabel("introduction.done");
  const total = introduction.steps.length;
  const last = stepIndex >= total - 1;
  const skip = React.useCallback(() => onDismiss(false), [onDismiss]);
  const next = React.useCallback(() => (last ? onDismiss(true) : onStepIndexChange(stepIndex + 1)), [last, onDismiss, onStepIndexChange, stepIndex]);
  const back = React.useCallback(() => onStepIndexChange(Math.max(0, stepIndex - 1)), [onStepIndexChange, stepIndex]);
  useControlKeybinding("ui.introduction.skip", skip, { enableOnFormTags: true, enabled: shellActive }, [skip, shellActive]);

  React.useEffect(() => {
    const onKey = (event: KeyboardEvent): void => {
      if (event.key !== "Enter" || event.defaultPrevented || !window.matchMedia("(pointer: fine)").matches) return;
      const target = event.target instanceof Element ? event.target : null;
      if (target !== null && (INTERACTIVE_TARGET.test(target.tagName) || target.closest("[contenteditable='true']") !== null)) return;
      event.preventDefault();
      next();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [next]);

  React.useEffect(() => {
    let frame = 0;
    const again = (): void => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => setTick((value) => value + 1));
    };
    window.addEventListener("resize", again);
    window.addEventListener("scroll", again, { capture: true, passive: true });
    window.visualViewport?.addEventListener("resize", again);
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(again);
    if (boxRef.current !== null) observer?.observe(boxRef.current);
    if (bodyRef.current !== null) observer?.observe(bodyRef.current);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener("resize", again);
      window.removeEventListener("scroll", again, { capture: true });
      window.visualViewport?.removeEventListener("resize", again);
      observer?.disconnect();
    };
  }, [stepIndex]);

  React.useLayoutEffect(() => {
    const box = boxRef.current;
    const body = bodyRef.current;
    if (box === null || body === null) return;
    const viewport = { width: window.innerWidth, height: window.innerHeight };
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
    const targets = selector === null ? [] : [...document.querySelectorAll(selector)];
    const first = targets[0];
    let spotlight: IntroductionRect | null = null;
    if (first !== undefined) {
      const union = targets.map(rectOf).reduce((a, b) => ({ top: Math.min(a.top, b.top), left: Math.min(a.left, b.left), width: Math.max(a.left + a.width, b.left + b.width) - Math.min(a.left, b.left), height: Math.max(a.top + a.height, b.top + b.height) - Math.min(a.top, b.top) }));
      const heading = first.querySelector(HEADING);
      const controls = [...first.querySelectorAll(FOCUSABLE)].map(rectOf).filter((rect) => rect.width > 0 && rect.height > 0);
      spotlight = introductionSpotlightRect(union, viewport.height, { heading: heading === null ? null : rectOf(heading), controls });
    }
    const insets = insetsOf(chromeSelectors, viewport);
    const natural = { width: widthRem * rem, height: box.offsetHeight - body.clientHeight + body.scrollHeight };
    const placement = placeIntroductionCoachmark({ viewport, box: natural, spotlight, bottomInset: insets.bottom, topInset: insets.top });
    if (spotlight !== null && placement.mode === "sheet") {
      const scroller = scrollerOf(first!);
      reserveRoom(reserved, scroller, viewport.height - insets.bottom - placement.top + INTRODUCTION_COACHMARK.offsetPx + INTRODUCTION_COACHMARK.sheetMarginPx);
      const delta = introductionSheetScrollDelta(spotlight, placement.top, insets.top);
      if (Math.abs(delta) > 1 && scroller !== null) scroller.scrollBy({ top: -delta, behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
    } else {
      reserveRoom(reserved, null, 0);
      if (spotlight !== null && (spotlight.top < 0 || spotlight.top + spotlight.height > viewport.height)) first?.scrollIntoView({ block: "center", behavior: "auto" });
    }
    setSurveyed((previous) => (previous !== null && same(previous, { placement, spotlight }) ? previous : { placement, spotlight }));
  }, [selector, stepIndex, tick, anchored, chromeSelectors, widthRem]);

  React.useEffect(() => {
    titleRef.current?.focus({ preventScroll: true });
  }, [stepIndex]);

  React.useEffect(() => {
    const root = shell?.rootRef.current ?? document.documentElement;
    root.setAttribute("data-introduction-active", "true");
    return () => root.removeAttribute("data-introduction-active");
  }, [shell]);

  React.useEffect(() => () => reserveRoom(reserved, null, 0), []);

  if (step === undefined) return null;
  const placement = surveyed?.placement;
  const paragraphs = splitIntroductionBodyParagraphs(resolveUiLocalizedText(step.body, terminology, locale));
  const title = resolveUiLocalizedText(step.title, terminology, locale);
  const ready = placement !== undefined;
  const arrowStyle = placement === undefined || placement.arrow === null ? undefined : placement.side === "left" || placement.side === "right" ? { top: placement.arrow } : { left: placement.arrow };
  const arrowSide = placement === undefined ? undefined : placement.mode === "sheet" ? "bottom" : placement.side ?? undefined;
  const logos = step.logos ?? [];
  return (
    <>
      <div data-slot="introduction-veil" data-level="dialog" aria-hidden="true" className={cn(veilClass, "z-tutorial")} style={{ position: "fixed", inset: 0, pointerEvents: "auto" }} />
      <div
        ref={boxRef}
        role="dialog"
        aria-modal="false"
        aria-labelledby={titleId}
        aria-describedby={bodyId}
        data-slot="introduction-coachmark"
        data-mode={placement?.mode}
        data-side={arrowSide}
        data-ready={ready || undefined}
        data-step={step.id}
        style={{ position: "fixed", zIndex: "calc(var(--z-tutorial) + 2)", top: placement?.top ?? 0, left: placement?.left ?? 0, width: placement?.width ?? widthRem * 16, maxHeight: placement?.maxHeight, visibility: ready ? "visible" : "hidden", display: "flex", flexDirection: "column" }}
      >
        {arrowStyle === undefined ? null : <span data-slot="introduction-coachmark-arrow" aria-hidden="true" data-side={arrowSide} style={arrowStyle} />}
        <div data-slot="introduction-coachmark-head">
          {logos.length === 0 ? null : (
            <div data-slot="introduction-coachmark-logos">
              {logos.map((logo, index) => <img key={index} src={logo.src} alt={logo.alt} />)}
            </div>
          )}
          <h2 ref={titleRef} id={titleId} tabIndex={-1} data-slot="introduction-info-box-title">{title}</h2>
          <button type="button" id="ui.introduction.skip" data-slot="introduction-close" data-kind="tertiary" onClick={skip}>{skipLabel}</button>
        </div>
        <Scrollable ref={bodyRef} id={bodyId} style={{ height: "auto", minHeight: 0, flex: "0 1 auto" }}>
          <div data-slot="introduction-coachmark-body">
            {paragraphs.map((paragraph, index) => <p key={index} data-slot="introduction-body-paragraph">{paragraph}</p>)}
          </div>
        </Scrollable>
        <div data-slot="introduction-coachmark-foot">
          <div data-slot="introduction-step-chip">
            <span data-slot="introduction-progress">{formatProgress === undefined ? `${stepIndex + 1} / ${total}` : formatProgress(stepIndex + 1, total)}</span>
            <span data-slot="introduction-dots" aria-hidden="true">
              {introduction.steps.map((candidate, index) => <i key={candidate.id} data-current={index === stepIndex || undefined} data-done={index < stepIndex || undefined} />)}
            </span>
          </div>
          <div data-slot="introduction-coachmark-actions">
            {stepIndex > 0 ? <button type="button" id="ui.introduction.back" data-kind="secondary" onClick={back}>{backLabel}</button> : null}
            <button type="button" id="ui.introduction.next" data-kind="primary" onClick={next}>{last ? doneLabel : nextLabel}</button>
          </div>
        </div>
      </div>
    </>
  );
};

type Reserved = { readonly element: HTMLElement; readonly padding: string; readonly base: number; room: number };

/** 🛏️ Makes room at the end of the scroller for the phone sheet that covers its bottom, so even the last tile can be scrolled up above it; `scroller` `null` gives the room back. */
function reserveRoom(held: React.MutableRefObject<Reserved | null>, scroller: HTMLElement | null, room: number): void {
  const current = held.current;
  if (current !== null && current.element !== scroller) {
    current.element.style.paddingBottom = current.padding;
    held.current = null;
  }
  if (scroller === null) return;
  const next = (held.current ??= { element: scroller, padding: scroller.style.paddingBottom, base: parseFloat(getComputedStyle(scroller).paddingBottom) || 0, room: -1 });
  const rounded = Math.round(room);
  if (next.room === rounded) return;
  next.room = rounded;
  scroller.style.paddingBottom = `${next.base + rounded}px`;
}

function scrollerOf(element: Element): HTMLElement | null {
  for (let node = element.parentElement; node !== null; node = node.parentElement) {
    const { overflowY } = getComputedStyle(node);
    if ((overflowY === "auto" || overflowY === "scroll") && node.scrollHeight > node.clientHeight) return node;
  }
  return document.scrollingElement as HTMLElement | null;
}

function same(a: Surveyed, b: Surveyed): boolean {
  const x = a.placement;
  const y = b.placement;
  const r = (left: IntroductionRect | null, right: IntroductionRect | null): boolean => left === right || (left !== null && right !== null && left.top === right.top && left.left === right.left && left.width === right.width && left.height === right.height);
  return x.mode === y.mode && x.side === y.side && x.top === y.top && x.left === y.left && x.width === y.width && x.maxHeight === y.maxHeight && x.arrow === y.arrow && r(a.spotlight, b.spotlight);
}
