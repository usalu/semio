/** 🖼️ The stage of the section and floor plan playgrounds: placed figures drawn through the shared evaluator at one true scale, grabbed by pointer or keyboard.
 *
 * The side and front elevation stand their figures on a ground line (metres ticked along it); the plan is the ground seen from above, `lengthM` by `depthM` with a metre grid and the axes through the origin, and a figure is grabbed by its footprint and dragged in both directions.
 * A figure plays on the shared timeline through its own track (`track`), so the section and the plan always show the instant the 3D playground shows. A little play (hop, pat) answers a drop unless motion is reduced or the reader switched it off.
 *
 * @see ../📐️geometry/🟦️.ts — positions and drags
 * @see ../../📍️placed/🟦️.tsx — the figure
 */
import { useEffect, useLayoutEffect, useImperativeHandle, type Ref, useMemo, useRef, useState, type KeyboardEvent as ReactKeyboardEvent, type PointerEvent as ReactPointerEvent, type ReactElement } from "react";
import { formatNumber } from "@teaching/staffage";
import type { Asset, PlanarViewpoint, Styling } from "@teaching/staffage";
import { useClock, type StaffageClock } from "../../⏱️clock/🟦️.ts";
import { ContextActions, targetAnchor } from "../../🪟️chrome/📋️context/🟦️.tsx";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import type { Placement, Playground } from "../../💾️persistence/🟦️.ts";
import { figureAir, type AirView, type FigureAir } from "../../🌊️flow/🌬️air/🟦️.ts";
import { PlacedFigure } from "../../📍️placed/🟦️.tsx";
import type { Row } from "../../🔎️search/🟦️.ts";
import { PlacedFlow } from "../🌊️flow/🟦️.tsx";
import { linePosition } from "../🧱️compose/🟦️.ts";
import { PAD_PX, dragPosition, extentM, hitBox } from "../📐️geometry/🟦️.ts";
import { headingAt, positionAt, routeVertices } from "../🚶️movement/🟦️.ts";

const HOP_MS = 520;

/** 🎬️ A reaction to answer: which placement and a counter that makes the same placement react again. */
export type Reaction = { readonly id: string; readonly token: number };

/** 📐️ The stage in pixels. */
export type StageSizes = { readonly pxPerMm: number; readonly metrePx: number; readonly groundPx: number; readonly widthPx: number; readonly heightPx: number };

/** 🧭️ The turn of a placement in the plan: a mirror across its forward axis (a lateral flip), then the yaw about its ground point, positive yaw turning the forward direction to the left, which is up the page. */
export function planTurn(yawDeg: number, mirrored: boolean): string {
  return `rotate(${-yawDeg}deg)${mirrored ? " scaleY(-1)" : ""}`;
}

function Placed(props: { readonly placement: Placement; readonly row: Row | undefined; readonly styling: Styling | undefined; readonly xM: number; readonly zM: number; readonly dragging: boolean; readonly directMotion: boolean; readonly selected: boolean; readonly reaction: Reaction | null; readonly playful: boolean; readonly pg: Playground; readonly viewpoint: PlanarViewpoint; readonly sizes: StageSizes; readonly clock: StaffageClock; readonly timelineS: number; readonly onTimeline: boolean; readonly interactive: boolean; readonly flowAir: FigureAir | null; readonly flowTheme: "light" | "dark"; readonly onSelect: () => void; readonly onContext: (point: { x: number; y: number }) => void; readonly onKey: (event: ReactKeyboardEvent) => void; readonly onDown: (event: ReactPointerEvent) => void; readonly onMove: (event: ReactPointerEvent) => void; readonly onUp: (event: ReactPointerEvent) => void; readonly onCancel: (event: ReactPointerEvent) => void }): ReactElement {
  const { placement, row, xM, zM, selected, reaction, playful, pg, viewpoint, sizes, interactive } = props;
  const { language, t } = useArchive();
  const hop = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const turn = useRef<HTMLDivElement>(null);
  const latest = useRef(props); latest.current = props;
  const [liveMirror, setLiveMirror] = useState(placement.mirrored);
  const mirrorRef = useRef(placement.mirrored);
  const pat = useRef<HTMLSpanElement>(null);
  const place = linePosition(viewpoint, { xM, zM }, pg);
  const xPx = PAD_PX + place.horizontalM * sizes.metrePx;
  const groundPx = sizes.groundPx - place.liftM * sizes.metrePx;
  const order = Math.round(place.nearness * 100) + 10_000;
  const asset: Asset | undefined = row?.asset;
  const title = row?.entry.title[language] ?? placement.asset;
  const box = hitBox(viewpoint, asset?.dimensions, sizes.metrePx);
  const updateMotion = (): void => {
    const p = latest.current;
    if (!p.interactive || !p.directMotion) return;
    const time = p.clock.state.timeS;
    const point = p.dragging ? { xM: p.xM, zM: p.zM } : positionAt(p.placement, time, p.timelineS);
    const yaw = p.placement.yawDeg + headingAt(p.placement, time, p.timelineS);
    const flip = p.viewpoint === "elevation" && Math.cos(yaw * Math.PI / 180) < 0 ? !p.placement.mirrored : p.placement.mirrored;
    const projected = linePosition(p.viewpoint, point, p.pg);
    const x = PAD_PX + projected.horizontalM * p.sizes.metrePx, y = p.sizes.groundPx - projected.liftM * p.sizes.metrePx;
    const depth = Math.round(projected.nearness * 100) + 10_000;
    const frame = hop.current, target = button.current;
    const attribute = (element: HTMLElement, name: string, value: string): void => { if (element.getAttribute(name) !== value) element.setAttribute(name, value); };
    const style = (element: HTMLElement, name: "left" | "top" | "zIndex" | "transform", value: string): void => { if (element.style[name] !== value) element.style[name] = value; };
    if (frame !== null) { style(frame, "left", `${x}px`); style(frame, "top", `${y}px`); style(frame, "zIndex", String(depth)); attribute(frame, "data-near", String(depth)); }
    if (target !== null) {
      const bounds = hitBox(p.viewpoint, p.row?.asset?.dimensions, p.sizes.metrePx);
      style(target, "left", `${x + bounds.left}px`); style(target, "top", `${y + bounds.top}px`); style(target, "zIndex", String(depth + 1));
      attribute(target, "data-x-m", String(point.xM)); attribute(target, "data-z-m", String(point.zM));
      attribute(target, "aria-label", t(p.viewpoint === "plan" ? "playground.placementLabelPlan" : "playground.placementLabel", { title: p.row?.entry.title[language] ?? p.placement.asset, x: formatNumber(point.xM, 2, language), z: formatNumber(point.zM, 2, language) }));
    }
    if (turn.current !== null && p.viewpoint === "plan") { style(turn.current, "transform", planTurn(yaw, p.placement.mirrored)); attribute(turn.current, "data-yaw-deg", String(yaw)); }
    if (mirrorRef.current !== flip) { mirrorRef.current = flip; setLiveMirror(flip); }
  };
  useLayoutEffect(() => { updateMotion(); });
  useEffect(() => {
    if (!interactive || !props.directMotion || (placement.path?.length ?? 0) === 0) return;
    return props.clock.subscribe(updateMotion);
  }, [props.clock, interactive, props.directMotion, placement, viewpoint, sizes, pg, language, t]);
  useEffect(() => {
    if (reaction === null || reaction.id !== placement.id || !playful) return;
    hop.current?.animate?.([{ transform: "scale(1.06, 0.88) translateY(0)" }, { transform: "scale(0.97, 1.05) translateY(-6px)", offset: 0.45 }, { transform: "scale(1, 1) translateY(0)" }], { duration: HOP_MS, easing: "cubic-bezier(.3,.7,.4,1)" });
    pat.current?.animate?.([{ opacity: 0.55, transform: "scaleX(0.4)" }, { opacity: 0, transform: "scaleX(1.4)" }], { duration: HOP_MS * 1.4, easing: "ease-out" });
  }, [reaction, placement.id, playful]);
  return (
    <>
      {asset === undefined || props.flowAir === null ? null : <PlacedFlow asset={asset} placement={placement} pg={pg} viewpoint={viewpoint} clock={props.clock} timelineS={props.timelineS} pxPerMm={sizes.pxPerMm} xPx={xPx} groundPx={groundPx} air={props.flowAir} theme={props.flowTheme} language={language} />}
      <div ref={hop} className="pointer-events-none absolute" style={{ left: xPx, top: groundPx, zIndex: order }} data-near={order}>
        {asset === undefined ? null : <div ref={turn} className="pointer-events-none absolute left-0 top-0" data-plan-turn={viewpoint === "plan" ? "" : undefined} data-yaw-deg={viewpoint === "plan" ? placement.yawDeg : undefined} data-flipped={viewpoint === "plan" ? placement.mirrored : undefined} style={viewpoint === "plan" ? { transform: planTurn(placement.yawDeg, placement.mirrored) } : undefined}><PlacedFigure asset={asset} styling={props.styling} selection={placement.pick} clock={props.clock} offsetS={placement.offsetS} {...(props.onTimeline ? { track: { input: placement, timelineS: props.timelineS } } : {})} view={pg.view} viewpoint={viewpoint} scale={pg.scale} language={language} pxPerMm={sizes.pxPerMm} xPx={0} groundPx={0} mirrored={props.directMotion ? liveMirror : placement.mirrored} label={title} /></div>}
        <span ref={pat} aria-hidden="true" className="absolute -top-[3px] left-0 h-1.5 w-12 -translate-x-1/2 rounded-[50%] bg-current opacity-0" />
      </div>
      {interactive ? (
        <button
          ref={button}
          type="button"
          aria-pressed={selected}
          aria-label={t(viewpoint === "plan" ? "playground.placementLabelPlan" : "playground.placementLabel", { title, x: formatNumber(xM, 2, language), z: formatNumber(zM, 2, language) })}
          data-placement={placement.id}
          data-selected={selected}
          data-x-m={xM}
          data-z-m={zM}
          onClick={props.onSelect}
          onContextMenu={(event) => { event.preventDefault(); props.onContext(event.clientX || event.clientY ? { x: event.clientX, y: event.clientY } : targetAnchor(event.currentTarget)); }}
          onKeyDown={(event) => { if (event.key === "ContextMenu" || (event.shiftKey && event.key === "F10")) { event.preventDefault(); props.onContext(targetAnchor(event.currentTarget)); } else props.onKey(event); }}
          onPointerDown={props.onDown}
          onPointerMove={props.onMove}
          onPointerUp={props.onUp}
          onPointerCancel={props.onCancel}
          onLostPointerCapture={props.onCancel}
          className={`absolute cursor-grab touch-none border-0 p-0 text-inherit active:cursor-grabbing focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current focus-visible:outline-solid ${selected ? "bg-current/10 outline-2 outline-offset-2 outline-current outline-solid" : "bg-transparent hover:bg-current/10 hover:outline-2 hover:outline-current hover:outline-solid"}`}
          style={{ left: xPx + box.left, top: groundPx + box.top, width: box.width, height: box.height, zIndex: order + 1 }}
        />
      ) : null}
    </>
  );
}

/** 🖼️ The stage of one planar viewpoint. `onDrop` commits a drag as one edit. */
export function PlanarStage(props: {
  readonly cancelDrag?: Ref<() => void>;
  readonly pg: Playground;
  readonly viewpoint: PlanarViewpoint;
  readonly byId: ReadonlyMap<string, Row>;
  readonly sizes: StageSizes;
  readonly interactive: boolean;
  readonly selected: string | null;
  readonly reaction: Reaction | null;
  readonly playful: boolean;
  readonly clock: StaffageClock;
  readonly timelineS: number;
  /** 🌬️ The air of the thermal view: each placement solves and draws its flow under it; `null` shows none (not the thermal view, or a page that is only a preview). */
  readonly air: AirView | null;
  readonly flowTheme: "light" | "dark";
  readonly stylings?: ReadonlyMap<string, Styling>;
  readonly onSelect: (id: string) => void;
  readonly onDuplicate: (id: string) => void;
  readonly onRemove: (id: string) => void;
  readonly onKey: (placement: Placement) => (event: ReactKeyboardEvent) => void;
  readonly onDrop: (placement: Placement, position: { readonly xM?: number; readonly zM?: number }) => void;
  readonly onPath: (placement: Placement, path: NonNullable<Placement["path"]>) => void;
}): ReactElement {
  const { pg, viewpoint, byId, sizes, interactive, selected, reaction, playful } = props;
  const { t, language } = useArchive();
  useClock(props.air === null ? null : props.clock);
  const airKey = JSON.stringify(props.air);
  const flowAirs = useMemo(() => new Map(pg.placements.flatMap((placement) => {
    const asset = byId.get(placement.asset)?.asset;
    return asset === undefined || props.air === null ? [] : [[placement.id, figureAir(asset, props.air)] as const];
  })), [pg.placements, byId, airKey]);
  const [menu, setMenu] = useState<string | null>(null);
  const [menuAnchor, setMenuAnchor] = useState({ x: 0, y: 0 });
  const [waypointMenu, setWaypointMenu] = useState<{ readonly id: string; readonly index: number } | null>(null);
  const [selectedWaypoint, setSelectedWaypoint] = useState<{ readonly id: string; readonly index: number } | null>(null);
  const menuOrigin = useRef<HTMLButtonElement | null>(null);
  const stageRef = useRef<HTMLDivElement>(null);
  const [drag, setDrag] = useState<{ readonly id: string; readonly xM?: number; readonly zM?: number } | null>(null);
  const [waypointDrag, setWaypointDrag] = useState<{ readonly id: string; readonly index: number; readonly xM: number; readonly zM: number } | null>(null);
  const waypointGesture = useRef<{ readonly pointerId: number; readonly x: number; readonly y: number; readonly xM: number; readonly zM: number } | null>(null);
  const gesture = useRef<{ readonly id: string; readonly pointerId: number; readonly startX: number; readonly startY: number; readonly xM: number; readonly zM: number; moved: boolean } | null>(null);
  const { acrossM, downM } = extentM(viewpoint, pg);
  const resetDrag = (): void => {
    gesture.current = null;
    setDrag(null);
  };
  useImperativeHandle(props.cancelDrag, () => resetDrag, []);
  const down = (placement: Placement) => (event: ReactPointerEvent): void => {
    if (event.button !== 0 || gesture.current !== null) return;
    props.onSelect(placement.id);
    event.currentTarget.setPointerCapture?.(event.pointerId);
    const position = positionAt(placement, props.clock.state.timeS, props.timelineS);
    gesture.current = { id: placement.id, pointerId: event.pointerId, startX: event.clientX, startY: event.clientY, xM: position.xM, zM: position.zM, moved: false };
  };
  const move = (event: ReactPointerEvent): void => {
    const g = gesture.current;
    if (g === null || g.pointerId !== event.pointerId) return;
    g.moved ||= Math.abs(event.clientX - g.startX) > 2 || Math.abs(event.clientY - g.startY) > 2;
    if (g.moved) setDrag({ id: g.id, ...dragPosition(viewpoint, g, { x: event.clientX - g.startX, y: event.clientY - g.startY }, sizes.metrePx, pg) });
  };
  const cancel = (event: ReactPointerEvent): void => {
    if (gesture.current === null || gesture.current.pointerId !== event.pointerId) return;
    resetDrag();
    if (event.currentTarget.hasPointerCapture?.(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
  };
  const up = (event: ReactPointerEvent): void => {
    const g = gesture.current;
    if (g === null || g.pointerId !== event.pointerId) return;
    cancel(event);
    if (!g.moved) return;
    const result = dragPosition(viewpoint, g, { x: event.clientX - g.startX, y: event.clientY - g.startY }, sizes.metrePx, pg);
    const placement = pg.placements.find((candidate) => candidate.id === g.id);
    if (placement === undefined) return;
    const changed = (result.xM !== undefined && result.xM !== g.xM) || (result.zM !== undefined && result.zM !== g.zM);
    if (changed) props.onDrop(placement, { ...(result.xM === undefined ? {} : { xM: result.xM }), ...(result.zM === undefined ? {} : { zM: result.zM }) });
  };
  const planGrid = viewpoint === "plan" ? { backgroundImage: "linear-gradient(to right, currentColor 1px, transparent 1px), linear-gradient(to bottom, currentColor 1px, transparent 1px)", backgroundSize: `${sizes.metrePx}px ${sizes.metrePx}px`, backgroundPosition: `${PAD_PX}px ${PAD_PX}px` } : {};
  return (
    <div ref={stageRef} role="group" aria-label={t(viewpoint === "plan" ? "playground.stagePlanLabel" : "playground.stageLabel", { count: pg.placements.length, scale: pg.scale })} className="relative" style={{ width: sizes.widthPx, height: sizes.heightPx }} data-metre-px={sizes.metrePx} data-viewpoint={viewpoint}>
      {interactive && selected !== null && pg.placements.some((item) => item.id === selected) ? <div className="sticky left-0 top-0 z-[30001] flex w-fit max-w-full gap-1" data-selection-actions="">
        <button type="button" aria-label={language === "de" ? "Aktionen für Platzierung" : "Placement actions"} aria-haspopup="menu" aria-expanded={menu !== null} className="min-h-11 min-w-11 border border-current bg-background px-2 text-foreground focus-visible:outline-2" onClick={(event) => { menuOrigin.current = event.currentTarget; setMenuAnchor(targetAnchor(event.currentTarget)); setWaypointMenu(null); setMenu(selected); }}>{language === "de" ? "Aktionen" : "Actions"} ⋯</button>
        {viewpoint === "plan" && selectedWaypoint?.id === selected && (pg.placements.find((item) => item.id === selected)?.path?.length ?? 0) > selectedWaypoint.index ? <button type="button" aria-label={`${language === "de" ? "Aktionen für Wegpunkt" : "Waypoint"} ${selectedWaypoint.index + 1}${language === "de" ? "" : " actions"}`} aria-haspopup="menu" aria-expanded={waypointMenu !== null} className="min-h-11 min-w-11 border border-current bg-background px-2 text-foreground focus-visible:outline-2" onClick={(event) => { menuOrigin.current = event.currentTarget; setMenuAnchor(targetAnchor(event.currentTarget)); setMenu(null); setWaypointMenu(selectedWaypoint); }}>{language === "de" ? "Wegpunkt" : "Waypoint"} {selectedWaypoint.index + 1} ⋯</button> : null}
      </div> : null}
      {viewpoint === "plan" ? (
        <>
          <div aria-hidden="true" className="pointer-events-none absolute opacity-15" style={{ left: PAD_PX, top: PAD_PX, width: acrossM * sizes.metrePx, height: downM * sizes.metrePx, ...planGrid }} />
          <div aria-hidden="true" className="absolute border border-current opacity-70" style={{ left: PAD_PX, top: PAD_PX, width: acrossM * sizes.metrePx, height: downM * sizes.metrePx }} />
          <div aria-hidden="true" className="absolute border-t border-dashed border-current opacity-60" style={{ left: PAD_PX, width: acrossM * sizes.metrePx, top: sizes.groundPx }} data-axis="x" />
          <div aria-hidden="true" className="absolute w-24 text-right font-mono text-[0.65rem] opacity-80" style={{ left: PAD_PX + acrossM * sizes.metrePx - 98, top: sizes.groundPx + 2 }}>{t("playground.axisAhead")}</div>
          <div aria-hidden="true" className="absolute font-mono text-[0.65rem] opacity-80" style={{ left: PAD_PX + 2, top: PAD_PX + 2 }}>{t("playground.axisLeft")}</div>
        </>
      ) : (
        <div aria-hidden="true" className="absolute border-t border-current opacity-70" style={{ left: PAD_PX, width: acrossM * sizes.metrePx, top: sizes.groundPx }} />
      )}
      {interactive && viewpoint === "plan" ? pg.placements.filter((placement) => placement.id === selected && (placement.path?.length ?? 0) > 0).map((placement) => (
        <svg key={placement.id} aria-hidden="true" className="pointer-events-none absolute inset-0" width={sizes.widthPx} height={sizes.heightPx}>
          <polyline fill="none" stroke="currentColor" strokeWidth="2" strokeDasharray="5 4" points={routeVertices(waypointDrag?.id === placement.id ? { ...placement, path: (placement.path ?? []).map((point, index) => waypointDrag.index === index ? waypointDrag : point) } : placement).map(({ point }) => `${PAD_PX + point.xM * sizes.metrePx},${sizes.groundPx - point.zM * sizes.metrePx}`).join(" ")} />
        </svg>
      )) : null}
      {interactive && viewpoint === "plan" ? pg.placements.filter((placement) => placement.id === selected).flatMap((placement) => (placement.path ?? []).map((point, index) => {
        const shown = waypointDrag?.id === placement.id && waypointDrag.index === index ? waypointDrag : point;
        const commit = (next: { readonly xM: number; readonly zM: number }): void => props.onPath(placement, (placement.path ?? []).map((entry, i) => i === index ? next : entry));
        const bounded = (xM: number, zM: number): { readonly xM: number; readonly zM: number } => ({ xM: Math.min(pg.lengthM, Math.max(0, xM)), zM: Math.min(pg.depthM / 2, Math.max(-pg.depthM / 2, zM)) });
        return <button key={`${placement.id}-${index}`} data-waypoint={index} type="button" aria-label={`${language === "de" ? "Wegpunkt" : "Waypoint"} ${index + 1}`} aria-pressed={selectedWaypoint?.id === placement.id && selectedWaypoint.index === index} className="absolute flex h-11 w-11 -translate-x-1/2 -translate-y-1/2 cursor-grab touch-none items-center justify-center rounded-full bg-transparent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-current" style={{ left: PAD_PX + shown.xM * sizes.metrePx, top: sizes.groundPx - shown.zM * sizes.metrePx, zIndex: 30000 }}
          onClick={() => setSelectedWaypoint({ id: placement.id, index })}
          onContextMenu={(event) => { event.preventDefault(); menuOrigin.current = event.currentTarget; setSelectedWaypoint({ id: placement.id, index }); setMenuAnchor(event.clientX || event.clientY ? { x: event.clientX, y: event.clientY } : targetAnchor(event.currentTarget)); setMenu(null); setWaypointMenu({ id: placement.id, index }); }}
          onKeyDown={(event) => { if (event.key === "ContextMenu" || (event.shiftKey && event.key === "F10")) { event.preventDefault(); menuOrigin.current = event.currentTarget; setSelectedWaypoint({ id: placement.id, index }); setMenuAnchor(targetAnchor(event.currentTarget)); setMenu(null); setWaypointMenu({ id: placement.id, index }); return; } const step = event.shiftKey ? 1 : 0.1; const delta = event.key === "ArrowLeft" ? [-step, 0] : event.key === "ArrowRight" ? [step, 0] : event.key === "ArrowUp" ? [0, step] : event.key === "ArrowDown" ? [0, -step] : null; if (delta !== null) { event.preventDefault(); commit(bounded(point.xM + delta[0]!, point.zM + delta[1]!)); } }}
          onPointerDown={(event) => { if (event.button !== 0) return; event.currentTarget.setPointerCapture?.(event.pointerId); waypointGesture.current = { pointerId: event.pointerId, x: event.clientX, y: event.clientY, xM: point.xM, zM: point.zM }; }}
          onPointerMove={(event) => { const gesture = waypointGesture.current; if (gesture === null || gesture.pointerId !== event.pointerId) return; setWaypointDrag({ id: placement.id, index, ...bounded(gesture.xM + (event.clientX - gesture.x) / sizes.metrePx, gesture.zM - (event.clientY - gesture.y) / sizes.metrePx) }); }}
          onPointerUp={(event) => { const gesture = waypointGesture.current; if (gesture === null || gesture.pointerId !== event.pointerId) return; waypointGesture.current = null; setWaypointDrag(null); const next = bounded(gesture.xM + (event.clientX - gesture.x) / sizes.metrePx, gesture.zM - (event.clientY - gesture.y) / sizes.metrePx); if (next.xM !== point.xM || next.zM !== point.zM) commit(next); }}
          onPointerCancel={() => { waypointGesture.current = null; setWaypointDrag(null); }}><span aria-hidden="true" className={`h-6 w-6 rounded-full border-2 border-current bg-background ${selectedWaypoint?.id === placement.id && selectedWaypoint.index === index ? "outline-2 outline-offset-2 outline-current" : ""}`} /></button>;
      })) : null}
      <div aria-hidden="true" className="absolute font-mono text-[0.65rem] opacity-80" style={{ left: PAD_PX, top: viewpoint === "plan" ? PAD_PX + downM * sizes.metrePx + 2 : sizes.groundPx + 2 }}>
        {Array.from({ length: Math.floor(acrossM) + 1 }, (_, metre) => (
          <span key={metre} className="absolute -translate-x-1/2 border-l border-current pl-px" style={{ left: metre * sizes.metrePx, height: metre % 5 === 0 ? 10 : 5 }}>
            {metre % 5 === 0 ? <span className="absolute left-0 top-2.5 -translate-x-1/2 whitespace-nowrap">{formatNumber(viewpoint === "front" ? metre - acrossM / 2 : metre, 0, language)} m</span> : null}
          </span>
        ))}
      </div>
      {menu !== null ? <ContextActions anchor={menuAnchor} label={language === "de" ? "Aktionen für Platzierung" : "Placement actions"} actions={[{ label: language === "de" ? "Duplizieren" : "Duplicate", run: () => props.onDuplicate(menu) }, { label: language === "de" ? "Entfernen" : "Remove", run: () => props.onRemove(menu) }]} close={(restore) => { if (restore) { if (menuOrigin.current?.isConnected) menuOrigin.current.focus(); else stageRef.current?.querySelectorAll<HTMLButtonElement>("[data-placement]").forEach((button) => { if (button.dataset.placement === menu) button.focus(); }); } setMenu(null); }} /> : null}
      {waypointMenu !== null ? <ContextActions anchor={menuAnchor} label={language === "de" ? "Wegpunktaktionen" : "Waypoint actions"} actions={[{ label: language === "de" ? "Wegpunkt entfernen" : "Remove waypoint", run: () => { const placement = pg.placements.find((item) => item.id === waypointMenu.id); if (placement) props.onPath(placement, (placement.path ?? []).filter((_, index) => index !== waypointMenu.index)); setSelectedWaypoint(null); } }]} close={(restore) => { if (restore) { if (menuOrigin.current?.isConnected) menuOrigin.current.focus(); else stageRef.current?.querySelector<HTMLButtonElement>(`[data-waypoint="${waypointMenu.index}"]`)?.focus(); } setWaypointMenu(null); }} /> : null}
      {pg.placements.map((placement) => {
        const position = interactive ? positionAt(placement, props.clock.state.timeS, props.timelineS) : placement;
        const yawDeg = placement.yawDeg + (interactive ? headingAt(placement, props.clock.state.timeS, props.timelineS) : 0);
        const mirrored = viewpoint === "elevation" && Math.cos(yawDeg * Math.PI / 180) < 0 ? !placement.mirrored : placement.mirrored;
        return <Placed key={placement.id} placement={props.air === null ? placement : { ...placement, yawDeg, mirrored }} row={byId.get(placement.asset)} styling={props.stylings?.get(placement.asset)} xM={drag?.id === placement.id && drag.xM !== undefined ? drag.xM : position.xM} zM={drag?.id === placement.id && drag.zM !== undefined ? drag.zM : position.zM} dragging={drag?.id === placement.id} directMotion={props.air === null} selected={selected === placement.id} reaction={reaction} playful={playful} pg={pg} viewpoint={viewpoint} sizes={sizes} clock={props.clock} timelineS={props.timelineS} flowAir={flowAirs.get(placement.id) ?? null} flowTheme={props.flowTheme} onTimeline={interactive} interactive={interactive} onSelect={() => { setMenu(null); setSelectedWaypoint(null); props.onSelect(placement.id); }} onContext={(point) => { menuOrigin.current = null; setMenuAnchor(point); setWaypointMenu(null); props.onSelect(placement.id); setMenu(placement.id); }} onKey={props.onKey(placement)} onDown={down(placement)} onMove={move} onUp={up} onCancel={cancel} />;
      })}
    </div>
  );
}
