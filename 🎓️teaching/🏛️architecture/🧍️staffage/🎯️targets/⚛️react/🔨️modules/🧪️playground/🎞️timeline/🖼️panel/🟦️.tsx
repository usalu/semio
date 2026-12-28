/** 🖼️ The timeline panel of the playgrounds: the one transport of the shared clock, and a row per placement whose window can be moved and resized.
 *
 * A row shows the window of its placement as a bar on the timeline (the repeats of its clip as ticks inside it) and a playhead for the clock. The bar's body is a slider for the start, its right edge a slider for the length (double-click or End on it: the window runs to the end of the timeline); both are native keyboard sliders
 * (Left and Right 0.1 s, Shift 1 s, Alt 0.01 s, Home and End) and drag with the pointer; a drag is one edit, committed when the pointer is released. Each row also pauses and resumes its placement on its own.
 *
 * @see ../🟦️.ts — the rules a window obeys
 * @see ../../../⏯️transport/🟦️.tsx — the transport
 */
import { useId, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type PointerEvent as ReactPointerEvent, type ReactElement } from "react";
import { formatNumber } from "@teaching/staffage";
import type { Asset } from "@teaching/staffage";
import { useClock, type StaffageClock } from "../../../⏱️clock/🟦️.ts";
import { useArchive } from "../../../🧭️context/🟦️.tsx";
import { useSize } from "../../../🥞️levels/🟦️.tsx";
import { Transport } from "../../../⏯️transport/🟦️.tsx";
import { Bar, Button, CheckField, Cell, Column, NumberField, ScrollPane, cn } from "../../../🪟️chrome/🟦️.tsx";
import { ContextActions, targetAnchor } from "../../../🪟️chrome/📋️context/🟦️.tsx";
import type { Placement } from "../../../💾️persistence/🟦️.ts";
import { clipDurationS, passS, phaseFractionAt, placementPlaybackPatch, routeClips, routeDuration, routeQuery } from "../🟦️.ts";

const LABEL_PX = 160;
const MIN_BAR_PX = 10;
const STEP_S = 0.05;

const roundTo = (value: number, step: number): number => Math.round(value / step) * step;

/** ⌨️ The change of a slider value a key asks for, or null: Left and Right 0.1 s (Shift 1 s, Alt 0.01 s), Home and End the ends. */
export function sliderStep(event: { readonly key: string; readonly shiftKey: boolean; readonly altKey: boolean }): { readonly deltaS: number } | { readonly to: "start" | "end" } | null {
  const size = event.altKey ? 0.01 : event.shiftKey ? 1 : 0.1;
  if (event.key === "ArrowLeft" || event.key === "ArrowDown") return { deltaS: -size };
  if (event.key === "ArrowRight" || event.key === "ArrowUp") return { deltaS: size };
  if (event.key === "Home") return { to: "start" };
  if (event.key === "End") return { to: "end" };
  return null;
}

type Drag = { readonly id: string; readonly kind: "start" | "length"; readonly pointerId: number; readonly target: Element; readonly moved: boolean; readonly originX: number; readonly originS: number; readonly startS: number; readonly durationS: number | null };
type PhaseDrag = { readonly id: string; readonly index: number; readonly pointerId: number; readonly target: Element; readonly originX: number; readonly originAt: number; readonly at: number };
type TrackActions = { readonly placement: Placement; readonly title: string; readonly endS: number; readonly origin: HTMLElement; readonly pointer?: { readonly x: number; readonly y: number } };

const owns = (drag: { readonly pointerId: number; readonly target: Element } | null, event: ReactPointerEvent): boolean => drag !== null && drag.pointerId === event.pointerId && drag.target === event.currentTarget;
const capture = (event: ReactPointerEvent): boolean => {
  try { event.currentTarget.setPointerCapture?.(event.pointerId); return true; } catch { return false; }
};
const release = (event: ReactPointerEvent): void => {
  try { if (event.currentTarget.hasPointerCapture?.(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId); } catch {}
};

/** 🎞️ The timeline panel. `onChange` is one edit of one placement (`text` is what the status line says); `onTimeline` sets the reader's timeline length or `null` for the longest window. */
export function TimelinePanel(props: {
  readonly placements: readonly Placement[];
  readonly assets: ReadonlyMap<string, Asset | undefined>;
  readonly titleOf: (asset: string) => string;
  readonly timelineS: number;
  readonly chosenS: number | null;
  readonly clock: StaffageClock;
  readonly selected: string | null;
  readonly onSelect: (id: string) => void;
  readonly onChange: (id: string, patch: Partial<Placement>, text: string) => void;
  readonly onTimeline: (timelineS: number | null) => void;
  readonly onDuplicate: (id: string) => string;
  readonly onRemove: (id: string) => void;
}): ReactElement {
  const { placements, assets, titleOf, timelineS, chosenS, clock, selected, onSelect, onChange, onTimeline } = props;
  const { t, language } = useArchive();
  const state = useClock(clock)!;
  const [attach, size] = useSize({ width: 800, height: 0 });
  const [drag, setDrag] = useState<Drag | null>(null);
  const [phaseDrag, setPhaseDrag] = useState<PhaseDrag | null>(null);
  const phaseGesture = useRef<PhaseDrag | null>(null);
  const [actions, setActions] = useState<TrackActions | null>(null);
  const menuId = useId();
  const changedSelection = useRef(false);
  const trackPx = Math.max(120, size.width - LABEL_PX);
  const pxPerS = trackPx / timelineS;
  const seconds = (value: number): string => `${formatNumber(value, 2, language)} s`;
  const ticks = (() => {
    const minStep = Math.max(1, 48 / pxPerS);
    const magnitude = 10 ** Math.floor(Math.log10(minStep));
    const step = [1, 2, 5, 10].find(multiplier => multiplier * magnitude >= minStep)! * magnitude;
    return Array.from({ length: Math.floor(Math.max(0, trackPx - 40) / (step * pxPerS)) + 1 }, (_, index) => index * step);
  })();
  const gesture = useRef<Drag | null>(null);
  const openActions = (request: TrackActions): void => {
    if (gesture.current !== null || phaseGesture.current !== null) return;
    changedSelection.current = false;
    onSelect(request.placement.id);
    setActions(request);
  };
  const seek = (timeS: number): void => {
    clock.pause();
    clock.seekPlayhead(timeS);
  };
  const focusTrack = (origin: HTMLElement, id: string | undefined): void => {
    changedSelection.current = true;
    const region = origin.closest<HTMLElement>("[data-timeline-scroll]");
    requestAnimationFrame(() => {
      const target = Array.from(region?.querySelectorAll<HTMLButtonElement>("[data-track-actions]") ?? []).find((trigger) => trigger.dataset.trackActions === id);
      (target ?? region)?.focus({ preventScroll: true });
    });
  };
  const waitDuration = (placement: Placement): number => { const asset = assets.get(placement.asset); return routeDuration(asset, placement, timelineS) - routeDuration(asset, { ...placement, dwells: undefined }, timelineS); };
  const begin = (placement: Placement, kind: Drag["kind"], event: ReactPointerEvent, windowS: number): void => {
    if (event.button !== 0 || gesture.current !== null || phaseGesture.current !== null || !capture(event)) return;
    onSelect(placement.id);
    gesture.current = { id: placement.id, kind, pointerId: event.pointerId, target: event.currentTarget, moved: false, originX: event.clientX, originS: kind === "start" ? placement.startS : Math.max(0.1, windowS - waitDuration(placement)), startS: placement.startS, durationS: placement.durationS };
  };
  const move = (event: ReactPointerEvent): void => {
    const g = gesture.current;
    if (g === null || !owns(g, event)) return;
    const deltaS = (event.clientX - g.originX) / pxPerS;
    if (Math.abs(event.clientX - g.originX) < 2 && !g.moved) return;
    const next = g.kind === "start" ? { ...g, moved: true, startS: Math.max(0, roundTo(g.originS + deltaS, STEP_S)) } : { ...g, moved: true, durationS: Math.max(0.1, roundTo(g.originS + deltaS, STEP_S)) };
    gesture.current = next;
    setDrag(next);
  };
  const end = (event: ReactPointerEvent): void => {
    const g = gesture.current;
    if (g === null || !owns(g, event)) return;
    gesture.current = null;
    release(event);
    setDrag(null);
    if (!g.moved || (g.kind === "start" ? g.startS === g.originS : g.durationS === g.originS)) return;
    if (g.kind === "start") onChange(g.id, { startS: g.startS }, t("playground.timeline.said.start", { title: titleOf(placements.find((placement) => placement.id === g.id)?.asset ?? g.id), start: seconds(g.startS) }));
    else if (g.durationS !== null) onChange(g.id, { durationS: g.durationS, autoTiming: false }, t("playground.timeline.said.length", { title: titleOf(placements.find((placement) => placement.id === g.id)?.asset ?? g.id), length: seconds(g.durationS) }));
  };
  const cancel = (event: ReactPointerEvent): void => {
    if (!owns(gesture.current, event)) return;
    gesture.current = null;
    setDrag(null);
    release(event);
  };
  const cancelPhase = (event: ReactPointerEvent): void => {
    if (!owns(phaseGesture.current, event)) return;
    phaseGesture.current = null;
    setPhaseDrag(null);
    release(event);
  };
  const changePhase = (placement: Placement, index: number, value: number): void => {
    const phases = placement.phases ?? [];
    const at = phaseFractionAt(phases, index, value);
    if (at === null || at === phases[index]?.at) return;
    onChange(placement.id, { phases: phases.map((phase, i) => i === index ? { ...phase, at } : phase) }, language === "de" ? "Phase geändert" : "Phase changed");
  };
  const keyed = (placement: Placement, kind: Drag["kind"], windowS: number) => (event: ReactKeyboardEvent): void => {
    const step = sliderStep(event);
    if (step === null) return;
    event.preventDefault();
    event.stopPropagation();
    const title = titleOf(placement.asset);
    if (kind === "start") {
      const startS = Math.max(0, "deltaS" in step ? roundTo(placement.startS + step.deltaS, 0.01) : step.to === "start" ? 0 : Math.max(0, timelineS - windowS));
      onChange(placement.id, { startS }, t("playground.timeline.said.start", { title, start: seconds(startS) }));
    } else if ("deltaS" in step) {
      const durationS = Math.max(0.1, roundTo(windowS - waitDuration(placement) + step.deltaS, 0.01));
      onChange(placement.id, { durationS, autoTiming: false }, t("playground.timeline.said.length", { title, length: seconds(durationS) }));
    } else if (step.to === "end") onChange(placement.id, { durationS: null, autoTiming: false }, t("playground.timeline.said.toEnd", { title }));
    else onChange(placement.id, { durationS: 0.1, autoTiming: false }, t("playground.timeline.said.length", { title, length: seconds(0.1) }));
  };
  return (
    <Column as="section" aria-label={t("playground.timeline.title")} data-timeline="" data-staffage-scroll-parent="">
      <Transport clock={clock} label={t("playground.timeline.transport")} />
      <Bar below="tablet">
        <CheckField label={t("playground.timeline.auto")} checked={chosenS === null} onChange={(auto) => onTimeline(auto ? null : timelineS)} />
        <NumberField label={t("playground.timeline.length")} unit="s" min={1} max={3600} step={0.5} value={chosenS ?? timelineS} onChange={(value) => value !== null && value >= 1 && onTimeline(value)} className="lg:max-w-48" />
      </Bar>
      <ScrollPane data-timeline-scroll="" role="region" aria-label={t("playground.timeline.tracks")} tabIndex={0}>
        <div ref={attach} className="relative overflow-clip" data-timeline-rows="">
          <div className="flex items-end border-t border-current/20 text-[0.65rem] text-muted-foreground" aria-hidden="true" data-border-probe-art="" data-timeline-ruler="">
            <span style={{ width: LABEL_PX }} className="shrink-0 px-single" />
            <div className="relative h-5 flex-1" style={{ width: trackPx }}>
              {ticks.map((tick) => (
                <span key={tick} className="absolute bottom-0 border-l border-current/50 pl-px font-mono" style={{ left: tick * pxPerS }}>{tick}s</span>
              ))}
            </div>
          </div>
          {placements.length === 0 ? <Cell className="py-single"><span className="text-xs text-muted-foreground">{t("playground.timeline.empty")}</span></Cell> : null}
          {placements.map((placement) => {
            const asset = assets.get(placement.asset);
            const title = titleOf(placement.asset);
            const clipS = asset === undefined ? 0 : clipDurationS(asset, placement.pick);
            const shown = drag?.id === placement.id ? { ...placement, startS: drag.startS, durationS: drag.durationS, autoTiming: drag.kind === "length" ? false : placement.autoTiming } : placement;
            const automatic = shown.autoTiming === true && (shown.path?.length ?? 0) > 0;
            const endS = shown.startS + routeDuration(asset, shown, timelineS);
            const routeWindows = asset === undefined ? [] : routeClips(asset, shown, shown.pick, timelineS);
            const windowS = Math.max(endS - shown.startS, 0.1);
            const query = asset === undefined ? null : routeQuery(asset, placement, placement.pick, state.timeS, timelineS);
            const phase = query?.kind !== "clip" ? "static" : placement.holdS !== null ? "held" : state.timeS < shown.startS ? "waiting" : state.timeS > endS ? "finished" : "running";
            const pass = routeWindows.length > 1 || !shown.loop ? 0 : passS(clipS, routeWindows[0] ?? shown) * pxPerS;
            const widthPx = Math.max(windowS * pxPerS, MIN_BAR_PX);
            const picked = selected === placement.id;
            return (
              <div key={placement.id} className={cn("flex items-center border-t border-current/20 hover:bg-muted/40 focus-within:bg-muted/40", picked && "bg-muted/60")} data-timeline-row={placement.id} data-phase={query === null ? "unavailable" : phase}
                onContextMenu={(event) => {
                  event.preventDefault();
                  const target = event.target instanceof Element ? event.target.closest<HTMLElement>("button, [role=slider]") : null;
                  const origin = target ?? event.currentTarget.querySelector<HTMLButtonElement>("[data-track-actions]");
                  if (origin === null) return;
                  openActions({ placement, title, endS, origin, ...(event.clientX || event.clientY ? { pointer: { x: event.clientX, y: event.clientY } } : {}) });
                }}
                onKeyDown={(event) => {
                  if (event.key !== "ContextMenu" && !(event.shiftKey && event.key === "F10")) return;
                  if (!(event.target instanceof HTMLElement)) return;
                  event.preventDefault();
                  event.stopPropagation();
                  openActions({ placement, title, endS, origin: event.target });
                }}>
                <div className="flex shrink-0 items-center gap-single px-single" style={{ width: LABEL_PX }}>
                  <Button variant="quiet" icon={placement.holdS === null ? "pause" : "play"} disabled={query?.kind !== "clip"} aria-label={t(placement.holdS === null ? "playground.asset.pauseOne" : "playground.asset.playOne", { title })} title={t(placement.holdS === null ? "playground.asset.pauseOne" : "playground.asset.playOne", { title })} aria-pressed={placement.holdS !== null} onClick={() => onChange(placement.id, placementPlaybackPatch(asset, placement, state.timeS, timelineS), t(placement.holdS === null ? "playground.asset.said.paused" : "playground.asset.said.playing", { title }))} />
                  <button type="button" title={title} aria-pressed={picked} data-shared-border-frame="" data-shared-border-edges="" onClick={() => onSelect(placement.id)} className={cn("min-w-0 flex-1 truncate border-0 bg-transparent p-0 text-left text-xs text-foreground", picked && "font-semibold")}>{title}</button>
                  <button type="button" data-track-actions={placement.id} aria-label={t("playground.timeline.actions", { title })} aria-haspopup="menu" aria-expanded={actions?.placement.id === placement.id} aria-controls={actions?.placement.id === placement.id ? menuId : undefined}
                    className="min-h-11 min-w-11 shrink-0 border-0 bg-transparent text-foreground hover:bg-current/10 focus-visible:outline-2"
                    onClick={(event) => actions?.placement.id === placement.id ? setActions(null) : openActions({ placement, title, endS, origin: event.currentTarget })}>⋯</button>
                </div>
                <div className="relative h-8 flex-1" style={{ width: trackPx }}>
                  <div
                    role="slider"
                    tabIndex={0}
                    data-shared-border-frame=""
                    data-shared-border-edges=""
                    aria-label={t("playground.timeline.startOf", { title })}
                    aria-valuemin={0}
                    aria-valuemax={Math.max(timelineS, shown.startS)}
                    aria-valuenow={Number(shown.startS.toFixed(2))}
                    aria-valuetext={seconds(shown.startS)}
                    data-bar={placement.id}
                    data-start-s={shown.startS}
                    data-end-s={endS}
                    onFocus={() => onSelect(placement.id)}
                    onKeyDown={keyed(placement, "start", windowS)}
                    onPointerDown={(event) => begin(placement, "start", event, windowS)}
                    onPointerMove={move}
                    onPointerUp={end}
                    onPointerCancel={cancel}
                    onLostPointerCapture={cancel}
                    className={cn("absolute inset-y-0 cursor-grab touch-none border-l border-current bg-[var(--accent)]/30 active:cursor-grabbing", picked && "bg-[var(--accent)]/55")}
                    style={{ left: shown.startS * pxPerS, width: widthPx, backgroundImage: pass > 4 ? `repeating-linear-gradient(90deg, transparent 0, transparent ${pass - 1}px, currentColor ${pass - 1}px, currentColor ${pass}px)` : undefined }}
                  >
                  </div>
                  {(placement.path?.length ?? 0) > 0 && (placement.phases ?? []).map((phase, index) => {
                    const at = phaseDrag?.id === placement.id && phaseDrag.index === index ? phaseDrag.at : phase.at;
                    const boundary = routeWindows.find((window) => window.at === phase.at && window.timing !== "dwell");
                    const timeFraction = boundary === undefined ? phase.at : (boundary.startS - shown.startS) / windowS;
                    const visibleFraction = Math.max(0, Math.min(1, timeFraction + at - phase.at));
                    const clip = asset?.clips.find((entry) => entry.id === phase.clip)?.title[language] ?? phase.clip;
                    const backward = boundary?.facing === "backward";
                    const direction = language === "de" ? (backward ? "rückwärts" : "vorwärts") : (backward ? "backward" : "forward");
                    const label = language === "de" ? `Phase ${index + 1}: ${clip}, ${direction}, für ${title}` : `Phase ${index + 1}: ${clip}, ${direction}, for ${title}`;
                    return <div key={index} role="slider" tabIndex={0} aria-label={label} aria-valuemin={1} aria-valuemax={99} aria-valuenow={Math.round(at * 100)} aria-valuetext={`${Math.round(at * 100)}%`} data-phase-boundary={index} onFocus={() => onSelect(placement.id)}
                      onKeyDown={(event) => { const step = sliderStep(event); if (step === null) return; event.preventDefault(); event.stopPropagation(); changePhase(placement, index, "deltaS" in step ? phase.at + step.deltaS / 10 : step.to === "start" ? 0.01 : 0.99); }}
                      onPointerDown={(event) => { if (event.button !== 0 || gesture.current !== null || phaseGesture.current !== null || !capture(event)) return; event.stopPropagation(); onSelect(placement.id); const next = { id: placement.id, index, pointerId: event.pointerId, target: event.currentTarget, originX: event.clientX, originAt: phase.at, at: phase.at }; phaseGesture.current = next; setPhaseDrag(next); }}
                      onPointerMove={(event) => { const current = phaseGesture.current; if (current === null || !owns(current, event)) return; const nextAt = phaseFractionAt(placement.phases ?? [], index, current.originAt + (event.clientX - current.originX) / widthPx); if (nextAt !== null) { const next = { ...current, at: nextAt }; phaseGesture.current = next; setPhaseDrag(next); } }}
                      onPointerUp={(event) => { const current = phaseGesture.current; if (current === null || !owns(current, event)) return; phaseGesture.current = null; setPhaseDrag(null); release(event); changePhase(placement, index, current.at); }}
                      onPointerCancel={cancelPhase}
                      onLostPointerCapture={cancelPhase}
                      className="absolute inset-y-0 z-10 w-2 -translate-x-1/2 cursor-ew-resize touch-none bg-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current" style={{ left: shown.startS * pxPerS + visibleFraction * widthPx }} />;
                  })}
                  {routeWindows.filter((window) => window.timing === "dwell").map((window, index) => {
                    const clipId = window.pick?.kind === "clip" ? window.pick.clip : "";
                    const clip = asset?.clips.find((entry) => entry.id === clipId)?.title[language] ?? clipId;
                    const label = language === "de" ? `Warteaktion ${index + 1}: ${clip}, ${seconds(window.startS)} bis ${seconds(window.endS)}` : `Wait action ${index + 1}: ${clip}, ${seconds(window.startS)} to ${seconds(window.endS)}`;
                    return <button key={`${window.startS}-${index}`} type="button" data-dwell-window={index} aria-label={label} title={label} onFocus={() => onSelect(placement.id)} onClick={() => { onSelect(placement.id); seek(window.startS); }} className="absolute inset-y-0 z-20 min-w-4 border border-current bg-background/80 text-xs focus-visible:outline-2" style={{ left: window.startS * pxPerS, width: Math.max(16, (window.endS - window.startS) * pxPerS) }}>Ⅱ</button>;
                  })}
                  <div
                    role="slider"
                    tabIndex={0}
                    data-shared-border-frame=""
                    data-shared-border-edges=""
                    aria-label={t("playground.timeline.lengthOf", { title })}
                    aria-valuemin={0.1}
                    aria-valuemax={Math.max(timelineS, windowS)}
                    aria-valuenow={Number(windowS.toFixed(2))}
                    aria-valuetext={!automatic && shown.durationS === null ? t("playground.timeline.toEnd", { length: seconds(windowS) }) : seconds(windowS)}
                    data-bar-end={placement.id}
                    onFocus={() => onSelect(placement.id)}
                    onKeyDown={keyed(placement, "length", windowS)}
                    onDoubleClick={() => onChange(placement.id, { durationS: null, autoTiming: false }, t("playground.timeline.said.toEnd", { title }))}
                    onPointerDown={(event) => begin(placement, "length", event, windowS)}
                    onPointerMove={move}
                    onPointerUp={end}
                    onPointerCancel={cancel}
                    onLostPointerCapture={cancel}
                    className="absolute inset-y-0 w-2 cursor-ew-resize touch-none bg-current"
                    style={{ left: shown.startS * pxPerS + widthPx - 8 }}
                  />
                </div>
              </div>
            );
          })}
          <div aria-hidden="true" data-playhead="" className="pointer-events-none absolute bottom-0 top-0 w-px bg-[var(--accent)]" style={{ left: LABEL_PX + state.timeS * pxPerS }} />
        </div>
      </ScrollPane>
      {actions === null ? null : <ContextActions id={menuId} label={t("playground.timeline.actions", { title: actions.title })} anchor={actions.pointer ?? targetAnchor(actions.origin)} {...(actions.pointer === undefined ? { trigger: actions.origin } : {})} actions={[
        { label: t("playground.timeline.seekStart"), run: () => seek(actions.placement.startS) },
        { label: t("playground.timeline.seekEnd"), run: () => seek(actions.endS) },
        { label: t("playground.duplicate"), run: () => focusTrack(actions.origin, props.onDuplicate(actions.placement.id)) },
        { label: t("playground.remove"), run: () => {
          const index = placements.findIndex((placement) => placement.id === actions.placement.id);
          focusTrack(actions.origin, (placements[index + 1] ?? placements[index - 1])?.id);
          props.onRemove(actions.placement.id);
        } },
      ]} close={(restore) => {
        setActions(null);
        if (restore && !changedSelection.current && actions.origin.isConnected) actions.origin.focus({ preventScroll: true });
      }} />}
    </Column>
  );
}
