import type { IntroductionDefinition, IntroductionLogo, IntroductionStepDefinition, IntroductionDemonstration } from "@semio-tech/framework-onboarding/declaration";
import { reactHostPort } from "@semio-tech/ui/elements/Ports/react";
import * as React from "react";
import { cn } from "@semio-tech/ui/modules/class-name-composition";
import { useShellScopeOptional, useIsActiveShellRoot, NULL_SHELL_ROOT_REF } from "@semio-tech/ui/elements/ShellScope";
import { useUiTerminology, resolveUiLocalizedText } from "@semio-tech/ui/modules/ui-terminology";
import { requireShellLocale, uiI18n } from "@semio-tech/ui/i18n";
import { elementIdSelector } from "@semio-tech/ui/elements/ElementId";
import { useSurfaceActive } from "@semio-tech/ui/elements/Surface";
import { availableViewportHeightPx } from "@semio-tech/ui/device";
import { useLabel } from "@semio-tech/ui/elements/Label";
import { usePointerDrag } from "@semio-tech/ui/elements/Panel";
import { useDragEscape } from "@semio-tech/ui/modules/pointer-drag";
import { useControlKeybinding } from "@semio-tech/ui/modules/control-keybinding-context";
import { veilClass } from "@semio-tech/ui/modules/surface-presentation";
import { WindowChrome, windowChromeTitleChipClass } from "@semio-tech/ui/elements/WindowChrome";
import { DragHandle } from "@semio-tech/ui/elements/DragHandle";
import { CloseIcon, Icon } from "@semio-tech/ui/elements/Icons";
import { ButtonGroup, ButtonGroupItem } from "@semio-tech/ui/elements/ButtonGroup";
import { createPortal } from "react-dom";
import { INTRODUCTION_CLEAR_RANGE_PX, INTRODUCTION_DOCK_REACH_PX, type IntroductionInfoBoxPosition, clampIntroductionInfoBoxPosition, clearIntroductionInfoBoxNearMisses, dockIntroductionInfoBox, introductionRectRelativeToHost, resolveIntroductionPlacement, splitIntroductionBodyParagraphs, useIntroductionAnchorRect, useIntroductionElevation } from "../📐️introduction-geometry/🟦️.ts";
import { INTRODUCTION_DEMO_NEXT_BUTTON_DEMONSTRATION, IntroductionDemonstrationOverlay } from "../🎬️introduction-demo/🟦️.tsx";
import { IntroductionCoachmark, type IntroductionCoachmarkOptions } from "./💬️coachmark/🟦️.tsx";
import { celebrateElement } from "../🧬️element-state/🟦️.ts";

export type UIIntroductionProps = {
  readonly introduction: IntroductionDefinition;
  readonly stepIndex: number;
  /** ✅️ Indices into the active step's `interactions` that are done — drives the checklist rows. */
  readonly completedInteractionIndices?: readonly number[];
  readonly onStepIndexChange: (index: number) => void;
  readonly onDismiss: (completed: boolean) => void;
  /** 💬️ `"coachmark"` presents the step as a bubble beside its target (a bottom sheet on phones) that never covers it, see {@link IntroductionCoachmark}; the default keeps the docked window chrome. */
  readonly presentation?: "chrome" | "coachmark";
  readonly coachmark?: IntroductionCoachmarkOptions;
};

/** 📐️ One row of an introduction step's {@link IntroductionLogo}s, all sharing one computed height
 * so the row fills its full width edge-to-edge with no logo dominating over another — the height isn't
 * guessed: it's solved from the row's measured width and each logo's own natural aspect ratio (`width /
 * sum-of-aspect-ratios`, accounting for the `gap-double` between logos), so it's exactly right for
 * whatever logos a step declares, never distorting any of them. */
function IntroductionLogoRow({ logos }: { readonly logos: readonly IntroductionLogo[] }) {
  const rowRef = reactHostPort.useRef<HTMLDivElement>(null);
  const [rowWidth, setRowWidth] = reactHostPort.useState(0);
  const [gapPx, setGapPx] = reactHostPort.useState(0);
  const [aspectRatios, setAspectRatios] = reactHostPort.useState<readonly (number | null)[]>(() => logos.map(() => null));

  reactHostPort.useEffect(() => {
    const el = rowRef.current;
    if (!el) return;
    const measure = () => {
      setRowWidth(el.getBoundingClientRect().width);
      setGapPx(parseFloat(getComputedStyle(el).columnGap) || 0);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const onLogoLoad = reactHostPort.useCallback((index: number, event: React.SyntheticEvent<HTMLImageElement>) => {
    const img = event.currentTarget;
    if (!img.naturalWidth || !img.naturalHeight) return;
    setAspectRatios((prev) => (prev[index] != null ? prev : prev.map((ratio, i) => (i === index ? img.naturalWidth / img.naturalHeight : ratio))));
  }, []);

  const aspectRatioSum = aspectRatios.reduce<number | null>((sum, ratio) => (sum == null || ratio == null ? null : sum + ratio), 0);
  const height = rowWidth > 0 && aspectRatioSum != null && aspectRatioSum > 0 ? (rowWidth - gapPx * (logos.length - 1)) / aspectRatioSum : undefined;

  return (
    <div ref={rowRef} className="flex w-full items-center gap-double" style={{ visibility: height == null ? "hidden" : "visible" }}>
      {logos.map((logo, index) => {
        const style = height != null ? { height } : { height: 0, width: 0 };
        return (
          <span key={index} className="inline-flex items-center">
            {logo.href ? (
              <a href={logo.href} target="_blank" rel="noopener noreferrer" className="inline-flex items-center transition-opacity hover:opacity-80">
                <img src={logo.src} alt={logo.alt} onLoad={(event) => onLogoLoad(index, event)} className={cn("w-auto object-contain", logo.darkSrc && "dark:hidden")} style={style} />
                {logo.darkSrc && <img src={logo.darkSrc} alt={logo.alt} onLoad={(event) => onLogoLoad(index, event)} className="hidden w-auto object-contain dark:block" style={style} />}
              </a>
            ) : (
              <>
                <img src={logo.src} alt={logo.alt} onLoad={(event) => onLogoLoad(index, event)} className={cn("w-auto object-contain", logo.darkSrc && "dark:hidden")} style={style} />
                {logo.darkSrc && <img src={logo.darkSrc} alt={logo.alt} onLoad={(event) => onLogoLoad(index, event)} className="hidden w-auto object-contain dark:block" style={style} />}
              </>
            )}
          </span>
        );
      })}
    </div>
  );
}

/** 🔭️ What a placement measured of the page beneath it, valid while the layout it was measured for is the same. */
export interface PlacementSurvey {
  key: string;
  readonly values: Map<string, unknown>;
}

/** 🔭️ The measurement `kind` of the layout `key`, taken once per layout: rendering again for another reason (the box was pressed, a label changed) reads no geometry, because every read of a page an animation keeps dirty forces a layout inside the pointer task. */
export function reuseSurvey<T>(survey: { current: PlacementSurvey }, key: string, kind: string, measure: () => T): T {
  if (survey.current.key !== key) survey.current = { key, values: new Map() };
  const { values } = survey.current;
  if (!values.has(kind)) values.set(kind, measure());
  return values.get(kind) as T;
}

/** 🧲️ The vertical and horizontal border lines of the elements matching `selector` beneath the info box, relative to the overlay host (the box itself and its ancestors are left out). */
function borderLines(selector: string, host: DOMRect, box: HTMLElement | null): { readonly xs: readonly number[]; readonly ys: readonly number[] } {
  const xs = new Set<number>();
  const ys = new Set<number>();
  for (const element of document.querySelectorAll<HTMLElement>(selector)) {
    if (box?.contains(element) || element.contains(box) || element.closest("[data-slot^='introduction-']")) continue;
    const rect = element.getBoundingClientRect();
    if (rect.width === 0 || rect.height === 0) continue;
    for (const x of [rect.left, rect.right]) xs.add(Math.round((x - host.left) * 2) / 2);
    for (const y of [rect.top, rect.bottom]) ys.add(Math.round((y - host.top) * 2) / 2);
  }
  return { xs: [...xs], ys: [...ys] };
}

/** 🧲️ The frames the info box docks onto. */
const underlyingBorderLines = (host: DOMRect, box: HTMLElement | null) => borderLines("[data-window-frame], [data-shared-border-frame]", host, box);

/** 🧲️ Every chip and frame line beneath the box, which the box keeps clear of. */
const underlyingChipLines = (host: DOMRect, box: HTMLElement | null) => borderLines("[data-window-frame], [data-shared-border-frame], [data-window-frame-chip], [data-slot^='demonstrator-pane-card'], [data-overview-card] *", host, box);

/** 🧲️ The info box's own chip and edge lines relative to its origin. */
function ownBorderLines(box: HTMLElement | null): { readonly xs: readonly number[]; readonly ys: readonly number[] } {
  const xs = new Set<number>([0]);
  const ys = new Set<number>([0]);
  if (!box) return { xs: [0], ys: [0] };
  const origin = box.getBoundingClientRect();
  xs.add(origin.width);
  ys.add(origin.height);
  for (const element of box.querySelectorAll<HTMLElement>("[data-window-frame-chip], [data-slot^='window-chrome-']")) {
    const rect = element.getBoundingClientRect();
    if (rect.width === 0 || rect.height === 0) continue;
    for (const x of [rect.left, rect.right]) xs.add(Math.round((x - origin.left) * 2) / 2);
    for (const y of [rect.top, rect.bottom]) ys.add(Math.round((y - origin.top) * 2) / 2);
  }
  return { xs: [...xs], ys: [...ys] };
}

/** 🎓️ Full-screen first-run walkthrough: a single fullscreen glass veil covers the screen, the
 * current step's `introduce`/`show` elements elevate above it (see `useIntroductionElevation`) and stay
 * crisp and interactive — `introduce` additionally pulses the introduced border on the precise element —
 * and an info box explains it (header {@link DragHandle} between title and step count repositions the box
 * for the current step; the box frame outline starts with the introduced highlight + thickness pulse, then
 * follows the shared surface-active lifecycle — click activates (primary stroke), click outside returns
 * to normal and never re-enters the introduced pulse for this step; each blank-line body paragraph
 * emphasizes only while the pointer is on that paragraph — see `[data-slot="introduction-body-paragraph"]:hover`
 * in `🎨️ui.css`).
 * Renders the declarative `IntroductionDefinition`/`IntroductionStepDefinition` contract. Every step
 * plays a ghost-cursor `IntroductionDemonstrationOverlay`: the step's own declared `demonstration` if
 * it has one, otherwise — for a purely informational step whose only way forward is the Next/Done
 * button — an automatic "click Next" demonstration (see `INTRODUCTION_DEMO_NEXT_BUTTON_DEMONSTRATION`),
 * so authors never have to spell that one out per step. */
export const UIIntroduction: React.FC<UIIntroductionProps> = ({ presentation, coachmark, ...props }) => (presentation === "coachmark" ? <IntroductionCoachmark {...props} {...coachmark} /> : <ChromeIntroduction {...props} />);

const ChromeIntroduction: React.FC<UIIntroductionProps> = ({ introduction, stepIndex, completedInteractionIndices, onStepIndexChange, onDismiss }) => {
  const introductionShellScope = useShellScopeOptional();
  const { terminology } = useUiTerminology();
  const locale = requireShellLocale(introductionShellScope?.i18n.resolvedLanguage ?? uiI18n.resolvedLanguage);
  const step: IntroductionStepDefinition | undefined = introduction.steps[stepIndex];
  const introduceSelector = step?.introduce ? elementIdSelector(step.introduce) : null;
  const introduceRect = useIntroductionAnchorRect(introduceSelector);
  const elevationIds = reactHostPort.useMemo((): readonly string[] => [...(step?.introduce ? [step.introduce] : []), ...(step?.show ?? [])], [step]);
  const elevated = useIntroductionElevation(elevationIds);
  const effectiveDemonstrations = reactHostPort.useMemo((): readonly IntroductionDemonstration[] => {
    if (!step) return [];
    const demonstrations = step.demonstrations ?? [];
    if (demonstrations.length === 0) return (step.interactions ?? []).length === 0 ? [INTRODUCTION_DEMO_NEXT_BUTTON_DEMONSTRATION] : [];
    const interactions = step.interactions ?? [];
    if (interactions.length === 0) return demonstrations;
    const completed = completedInteractionIndices ?? [];
    return demonstrations.filter((_, index) => index >= interactions.length || !completed.includes(index));
  }, [step, completedInteractionIndices]);
  const [viewport, setViewport] = reactHostPort.useState(() => ({ width: window.innerWidth, height: window.innerHeight }));
  const [boxSize, setBoxSize] = reactHostPort.useState({ width: 320, height: 160 });
  const boxRef = reactHostPort.useRef<HTMLDivElement>(null);
  const [surfaceActive, surfaceActiveProps] = useSurfaceActive(boxRef);
  const [introductionActivated, setIntroductionActivated] = reactHostPort.useState(false);
  const [dragPosition, setDragPosition] = reactHostPort.useState<IntroductionInfoBoxPosition | null>(null);
  const [dragging, setDragging] = reactHostPort.useState(false);
  const dragPositionRef = reactHostPort.useRef(dragPosition);
  dragPositionRef.current = dragPosition;
  const dragLayoutRef = reactHostPort.useRef({ placement: { top: 0, left: 0 }, boxSize, viewport });
  const surveyRef = reactHostPort.useRef<PlacementSurvey>({ key: "", values: new Map() });
  const dragSessionRef = reactHostPort.useRef<{ startTop: number; startLeft: number; pointerX: number; pointerY: number; before: IntroductionInfoBoxPosition | null } | null>(null);

  reactHostPort.useEffect(() => {
    if (surfaceActive) setIntroductionActivated(true);
  }, [surfaceActive]);

  const shellScope = useShellScopeOptional();
  const shellActive = useIsActiveShellRoot(shellScope?.rootRef ?? NULL_SHELL_ROOT_REF);
  const overlayHost = shellScope?.portalLayerRef.current ?? null;
  const overlayPositioned = Boolean(overlayHost);

  const measureOverlayViewport = reactHostPort.useCallback(() => {
    if (overlayHost) {
      setViewport({ width: overlayHost.clientWidth, height: overlayHost.clientHeight });
      return;
    }
    const visual = window.visualViewport;
    setViewport({ width: visual && visual.width > 0 ? visual.width : window.innerWidth, height: availableViewportHeightPx({ innerHeight: window.innerHeight, visualHeight: visual?.height }) });
  }, [overlayHost]);

  reactHostPort.useEffect(() => {
    const root = shellScope?.rootRef.current ?? document.documentElement;
    root.setAttribute("data-introduction-active", "true");
    return () => root.removeAttribute("data-introduction-active");
  }, [shellScope]);

  reactHostPort.useEffect(() => {
    measureOverlayViewport();
    const onResize = () => measureOverlayViewport();
    window.addEventListener("resize", onResize);
    const visual = window.visualViewport;
    visual?.addEventListener("resize", onResize);
    let observer: ResizeObserver | null = null;
    if (overlayHost && typeof ResizeObserver !== "undefined") {
      observer = new ResizeObserver(measureOverlayViewport);
      observer.observe(overlayHost);
    }
    return () => {
      window.removeEventListener("resize", onResize);
      visual?.removeEventListener("resize", onResize);
      observer?.disconnect();
    };
  }, [measureOverlayViewport, overlayHost]);

  reactHostPort.useEffect(() => {
    const el = boxRef.current;
    if (!el) return;
    const measure = () => setBoxSize((previous) => ({ width: el.style.width !== "" ? previous.width : el.offsetWidth, height: el.offsetHeight }));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [stepIndex]);

  reactHostPort.useEffect(() => {
    setDragPosition(null);
    setDragging(false);
    dragSessionRef.current = null;
    setIntroductionActivated(false);
  }, [stepIndex]);

  const skipLabel = useLabel("introduction.skip");
  const backLabel = useLabel("introduction.back");
  const nextLabel = useLabel("introduction.next");
  const doneLabel = useLabel("introduction.done");

  const isLast = stepIndex >= introduction.steps.length - 1;
  const skip = reactHostPort.useCallback(() => onDismiss(false), [onDismiss]);
  const next = reactHostPort.useCallback(() => {
    if (isLast) onDismiss(true);
    else onStepIndexChange(stepIndex + 1);
  }, [isLast, onDismiss, onStepIndexChange, stepIndex]);
  const back = reactHostPort.useCallback(() => onStepIndexChange(Math.max(0, stepIndex - 1)), [onStepIndexChange, stepIndex]);
  const interactions = step?.interactions ?? [];
  const advanceByButton = interactions.length === 0;

  const interactionLabelRefs = reactHostPort.useRef<Map<number, HTMLSpanElement>>(new Map());
  const prevCompletedRef = reactHostPort.useRef<{ stepIndex: number; indices: readonly number[] }>({ stepIndex, indices: [] });
  reactHostPort.useEffect(() => {
    const prev = prevCompletedRef.current;
    const current = completedInteractionIndices ?? [];
    if (prev.stepIndex === stepIndex) {
      for (const index of current) {
        if (!prev.indices.includes(index)) {
          const label = interactionLabelRefs.current.get(index);
          if (label) celebrateElement(label);
        }
      }
    }
    prevCompletedRef.current = { stepIndex, indices: current };
  }, [stepIndex, completedInteractionIndices]);

  const dragPointerProps = usePointerDrag<HTMLSpanElement>({
    onStart: (event) => {
      event.preventDefault();
      event.stopPropagation();
      const start = dragPositionRef.current ?? dragLayoutRef.current.placement;
      dragSessionRef.current = { startTop: start.top, startLeft: start.left, pointerX: event.clientX, pointerY: event.clientY, before: dragPositionRef.current };
      setDragging(true);
    },
    onMove: (event) => {
      const session = dragSessionRef.current;
      if (!session) return;
      const { boxSize: size, viewport: vp } = dragLayoutRef.current;
      setDragPosition(
        clampIntroductionInfoBoxPosition(
          {
            top: session.startTop + (event.clientY - session.pointerY),
            left: session.startLeft + (event.clientX - session.pointerX),
          },
          size,
          vp,
          0,
        ),
      );
    },
    onEnd: () => {
      dragSessionRef.current = null;
      setDragging(false);
    },
    onCancel: () => {
      dragSessionRef.current = null;
      setDragging(false);
    },
  });

  const abandonMove = reactHostPort.useCallback(() => {
    const session = dragSessionRef.current;
    dragSessionRef.current = null;
    setDragging(false);
    if (session) setDragPosition(session.before);
  }, []);
  useDragEscape(dragging, abandonMove);

  const naturalWidthRef = reactHostPort.useRef<{ readonly key: string; readonly width: number } | null>(null);
  const widthStretchedRef = reactHostPort.useRef(false);
  useControlKeybinding("ui.introduction.skip", skip, { enableOnFormTags: true, enabled: shellActive }, [skip, shellActive]);
  useControlKeybinding("ui.introduction.next", () => advanceByButton && next(), { enableOnFormTags: true, enabled: shellActive && advanceByButton }, [advanceByButton, next, shellActive]);
  useControlKeybinding("ui.introduction.back", back, { enableOnFormTags: true, enabled: shellActive }, [back, shellActive]);

  if (!step) return null;

  const stepTitle = resolveUiLocalizedText(step.title, terminology, locale);
  const bodyParagraphs = splitIntroductionBodyParagraphs(resolveUiLocalizedText(step.body, terminology, locale));
  const surveyKey = [boxRef.current === null, stepIndex, viewport.width, viewport.height, boxSize.width, boxSize.height, introduceRect?.left, introduceRect?.top, introduceRect?.width, introduceRect?.height].join(",");
  const survey = <T,>(kind: string, make: () => T): T => reuseSurvey(surveyRef, surveyKey, kind, make);
  const hostRect = survey("host", () => overlayHost?.getBoundingClientRect() ?? null);
  const placementAnchor = introduceRect && hostRect ? introductionRectRelativeToHost(introduceRect, hostRect) : introduceRect;
  const naturalKey = `${stepIndex},${viewport.width},${viewport.height}`;
  if (naturalWidthRef.current?.key !== naturalKey && !widthStretchedRef.current && boxSize.width > 0) naturalWidthRef.current = { key: naturalKey, width: boxSize.width };
  const natural = naturalWidthRef.current?.key === naturalKey ? { width: naturalWidthRef.current.width, height: boxSize.height } : boxSize;
  const placed = resolveIntroductionPlacement(step.placement, placementAnchor, natural, viewport);
  const snapped = typeof document !== "undefined" ? dockIntroductionInfoBox(placed, natural, survey("underlying", () => underlyingBorderLines(hostRect ?? new DOMRect(0, 0, window.innerWidth, window.innerHeight), boxRef.current)), INTRODUCTION_DOCK_REACH_PX) : { ...placed, ...natural };
  const docked = snapped.width < natural.width - 0.5 ? { ...placed, ...natural } : snapped;
  const stretched = naturalWidthRef.current?.key === naturalKey && dragPosition === null && Math.abs(docked.width - natural.width) > 0.5;
  widthStretchedRef.current = stretched;
  const clearHost = hostRect ?? new DOMRect(0, 0, window.innerWidth, window.innerHeight);
  const boxPosition = typeof document === "undefined"
    ? { top: docked.top, left: docked.left }
    : stretched
      ? clampIntroductionInfoBoxPosition({ top: docked.top, left: docked.left }, { width: docked.width, height: boxSize.height }, viewport, 0)
      : clampIntroductionInfoBoxPosition(clearIntroductionInfoBoxNearMisses({ top: docked.top, left: docked.left }, survey("own", () => ownBorderLines(boxRef.current)), survey("chips", () => underlyingChipLines(clearHost, boxRef.current)), INTRODUCTION_DOCK_REACH_PX, INTRODUCTION_CLEAR_RANGE_PX), boxSize, viewport, 0);
  const restingPosition = { top: Math.round(boxPosition.top), left: Math.round(boxPosition.left) };
  dragLayoutRef.current = { placement: restingPosition, boxSize, viewport };
  const position = dragPosition ?? restingPosition;
  const overlayPositionClass = overlayPositioned ? "absolute" : "fixed";
  const veilBlocksPointer = step.introduce == null || elevated.has(step.introduce) || (step.show ?? []).some((id) => elevated.has(id));

  const overlay = (
    <>
      <div
        data-slot="introduction-veil"
        data-level="dialog"
        aria-hidden="true"
        onPointerDown={veilBlocksPointer ? skip : undefined}
        className={cn(veilClass, "z-tutorial inset-0", overlayPositionClass, veilBlocksPointer ? "pointer-events-auto cursor-pointer" : "pointer-events-none")}
      />
      <WindowChrome
        ref={boxRef}
        stackSlot="introduction-info-box"
        stackDataAttrs={dragging ? { "data-dragging": "true" } : undefined}
        stackBindProps={surfaceActiveProps}
        active={surfaceActive}
        borderKind={introductionActivated ? undefined : "introduced"}
        level="dialog"
        className={cn("pointer-events-auto z-tutorial w-fit max-w-[calc(100vw-2rem)] bg-transparent", overlayPositionClass)}
        style={{ top: position.top, left: position.left, width: stretched ? docked.width : undefined, maxWidth: stretched ? "none" : undefined, zIndex: "calc(var(--z-tutorial) + 2)" }}
        titleChips={
          <div data-hover-scope data-slot="introduction-info-box-chip" className={cn(windowChromeTitleChipClass, "!h-auto max-w-none shrink overflow-visible whitespace-normal")}>
            <span data-slot="introduction-info-box-title" className="min-w-0 flex-1 break-words whitespace-normal text-sm leading-normal font-medium">
              {stepTitle}
            </span>
            <div data-slot="introduction-info-box-drag" className="flex shrink-0 items-center justify-center">
              <DragHandle {...dragPointerProps} emphasized={dragging} />
            </div>
          </div>
        }
        close={{
          id: "ui.introduction.skip",
          slot: "introduction-close",
          icon: <CloseIcon className="size-small" />,
          label: skipLabel,
          onClick: skip,
        }}
        body={
          <div data-slot="introduction-info-box-content" className="max-w-sm">
            {bodyParagraphs.length > 0 && (
              <div data-slot="introduction-body" className="mb-double flex flex-col gap-double">
                {bodyParagraphs.map((paragraph, index) => (
                  <p key={index} data-slot="introduction-body-paragraph" className="whitespace-pre-line text-xs text-muted-foreground">
                    {paragraph}
                  </p>
                ))}
              </div>
            )}
            {step.logos && step.logos.length > 0 && (
              <div className="mb-double flex flex-col gap-double">
                {[step.logos.slice(0, -1), step.logos.slice(-1)]
                  .filter((row) => row.length > 0)
                  .map((row, rowIndex) => (
                    <IntroductionLogoRow key={rowIndex} logos={row} />
                  ))}
              </div>
            )}
            {interactions.length > 0 && (
              <ul data-slot="introduction-interactions" className="mb-double flex flex-col gap-half text-xs">
                {interactions.map((interaction, index) => {
                  const done = completedInteractionIndices?.includes(index) ?? false;
                  return (
                    <li key={index} data-completed={done || undefined} className={cn("flex items-center gap-single", done ? "text-foreground" : "text-muted-foreground")}>
                      <Icon icon={done ? "check" : "circle"} size="small" />
                      {step.ordered && <span data-slot="introduction-interaction-index">{index + 1}.</span>}
                      <span
                        ref={(el) => {
                          if (el) interactionLabelRefs.current.set(index, el);
                          else interactionLabelRefs.current.delete(index);
                        }}
                        data-slot="introduction-interaction-label"
                        className="inline-flex items-center"
                      >
                        {resolveUiLocalizedText(interaction.label, terminology, locale)}
                      </span>
                    </li>
                  );
                })}
              </ul>
            )}
          </div>
        }
        footerCenterChips={
          <div data-slot="introduction-step-chip" className={windowChromeTitleChipClass}>
            <span className="px-single text-xs text-muted-foreground transition-colors group-hover:text-emphasized">
              {stepIndex + 1} / {introduction.steps.length}
            </span>
          </div>
        }
        footerLeftChips={stepIndex > 0 ? <div data-shared-border-cells="" className="flex flex-1 items-stretch"><ButtonGroup className="w-full"><ButtonGroupItem id="ui.introduction.back" variant="ghost" icon="chevron-left" text={backLabel} className="flex-1 justify-between" onClick={back} /></ButtonGroup></div> : undefined}
        footerRightChips={advanceByButton ? <div data-shared-border-cells="" className="flex flex-1 items-stretch"><ButtonGroup className="w-full"><ButtonGroupItem id="ui.introduction.next" icon={isLast ? "check" : "chevron-right"} text={isLast ? doneLabel : nextLabel} className="flex-1 justify-between" onClick={next} /></ButtonGroup></div> : undefined}
        bodyClassName="p-double"
      />
      {effectiveDemonstrations.length > 0 && <IntroductionDemonstrationOverlay key={step.id} demonstrations={effectiveDemonstrations} />}
    </>
  );

  if (overlayHost && typeof document !== "undefined") {
    return createPortal(overlay, overlayHost);
  }
  return overlay;
};
