/** 🖼️ The court board: a top-down tactics board drawn as inline SVG from positions in the volleyball frame. It is the accessible twin of the 3D stage, with every figure also listed as text, and it serves the rotation pages, the setup's tappable mini court and the simulator's board.
 *
 * Frame: the net is the top edge, our half lies below it, `z` runs to the right of a player who faces the net. Teams differ by shape and label, never by colour alone; the selected player has a ring and a bold label.
 *
 * @see ../🔌️library/🟦️.ts — the frame this board follows
 * @see https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html — colour is never the only cue
 */
import { useId, type ReactElement } from "react";
import { COURTS } from "../🔌️library/📚️catalogs/🟦️.ts";
import type { Discipline } from "../🔌️library/🟦️.ts";

/** 🧍️ One figure on the board. */
export type BoardPlayer = { readonly id: string; readonly label: string; readonly x: number; readonly z: number; readonly team?: "home" | "away"; readonly selected?: boolean; readonly related?: boolean; readonly facingRad?: number; readonly description: string };
/** 📍️ A marked spot. */
export type BoardMarker = { readonly id: string; readonly x: number; readonly z: number; readonly label?: string };
/** ➡️ A polyline. */
export type BoardArrow = { readonly id: string; readonly points: readonly { readonly x: number; readonly z: number }[]; readonly kind: "movement" | "ball" | "overlap" };
/** 📏️ A helper line with its verdict. */
export type BoardGuide = { readonly id: string; readonly from: { readonly x: number; readonly z: number }; readonly to: { readonly x: number; readonly z: number }; readonly status: "ok" | "fault" | "info"; readonly label?: string };
/** 🔲️ A tappable zone of the half court. */
export type BoardZone = { readonly zone: number; readonly label: string; readonly selected?: boolean };

const ZONE_BOX: Readonly<Record<number, { readonly x0: number; readonly x1: number; readonly z0: number; readonly z1: number }>> = {
  1: { x0: -9, x1: -3, z0: 1.5, z1: 4.5 },
  2: { x0: -3, x1: 0, z0: 1.5, z1: 4.5 },
  3: { x0: -3, x1: 0, z0: -1.5, z1: 1.5 },
  4: { x0: -3, x1: 0, z0: -4.5, z1: -1.5 },
  5: { x0: -9, x1: -3, z0: -4.5, z1: -1.5 },
  6: { x0: -9, x1: -3, z0: -1.5, z1: 1.5 },
};

/** 🖼️ The board. `half` shows our half only; `zones` makes the six indoor zones tappable buttons. */
export function CourtBoard(props: {
  readonly discipline: Discipline;
  readonly label: string;
  readonly players: readonly BoardPlayer[];
  readonly half?: boolean;
  readonly markers?: readonly BoardMarker[];
  readonly arrows?: readonly BoardArrow[];
  readonly guides?: readonly BoardGuide[];
  readonly ball?: { readonly x: number; readonly z: number; readonly trail?: readonly { readonly x: number; readonly z: number }[]; readonly visible: boolean };
  readonly zones?: { readonly items: readonly BoardZone[]; readonly legend: string; readonly onPick: (zone: number) => void };
  readonly className?: string;
  readonly caption?: string;
}): ReactElement {
  const { discipline, half = false, players, markers = [], arrows = [], guides = [], ball, zones } = props;
  const court = COURTS[discipline];
  const id = useId();
  const halfLength = court.lengthM / 2;
  const halfWidth = court.widthM / 2;
  const free = half ? 1.4 : court.freeM * 0.6;
  const top = half ? -1.2 : -(halfLength + free);
  const bottom = halfLength + free;
  const left = -(halfWidth + free);
  const width = court.widthM + free * 2;
  const height = bottom - top;
  const sx = (z: number): number => z;
  const sy = (x: number): number => -x;
  const path = (points: readonly { readonly x: number; readonly z: number }[]): string => points.map((point, index) => `${index === 0 ? "M" : "L"}${sx(point.z).toFixed(3)} ${sy(point.x).toFixed(3)}`).join(" ");
  const verdict = (status: BoardGuide["status"]): { stroke: string; dash: string | undefined } => status === "fault" ? { stroke: "var(--color-primary)", dash: "0.25 0.15" } : status === "ok" ? { stroke: "var(--color-secondary)", dash: undefined } : { stroke: "var(--color-muted-foreground)", dash: "0.1 0.2" };
  return (
    <figure className={props.className} style={{ margin: 0, position: "relative" }}>
      <svg viewBox={`${left} ${top} ${width} ${height}`} role="group" aria-labelledby={`${id}-label`} aria-describedby={`${id}-list`} preserveAspectRatio="xMidYMid meet" className="block h-full w-full" data-volleyball-board="" data-discipline={discipline}>
        <title id={`${id}-label`}>{props.label}</title>
        <defs>
          <marker id={`${id}-arrow`} viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" markerHeight="5" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="context-stroke" /></marker>
        </defs>
        <rect x={left} y={top} width={width} height={height} fill="var(--color-muted)" opacity="0.5" />
        <rect x={-halfWidth} y={half ? 0 : -halfLength} width={court.widthM} height={half ? halfLength : court.lengthM} fill={discipline === "beach" ? "color-mix(in oklab, var(--color-tertiary) 35%, var(--color-background))" : "color-mix(in oklab, var(--color-secondary) 18%, var(--color-background))"} stroke="var(--color-foreground)" strokeWidth="0.08" />
        {court.attackLineM > 0 ? <line x1={-halfWidth} x2={halfWidth} y1={court.attackLineM} y2={court.attackLineM} stroke="var(--color-foreground)" strokeWidth="0.05" strokeDasharray="0.2 0.12" /> : null}
        {court.attackLineM > 0 && !half ? <line x1={-halfWidth} x2={halfWidth} y1={-court.attackLineM} y2={-court.attackLineM} stroke="var(--color-foreground)" strokeWidth="0.05" strokeDasharray="0.2 0.12" /> : null}
        <line x1={-halfWidth - 0.6} x2={halfWidth + 0.6} y1={0} y2={0} stroke="var(--color-foreground)" strokeWidth="0.16" />
        {zones === undefined ? null : zones.items.map((item) => {
          const box = ZONE_BOX[item.zone]!;
          return (
            <g key={item.zone}>
              <rect x={box.z0} y={sy(box.x1)} width={box.z1 - box.z0} height={box.x1 - box.x0} fill={item.selected ? "var(--color-primary)" : "transparent"} opacity={item.selected ? 0.18 : 1} stroke="var(--color-foreground)" strokeWidth="0.03" strokeOpacity="0.4" />
              <text x={(box.z0 + box.z1) / 2} y={sy(box.x1) + 0.7} fontSize="0.55" textAnchor="middle" fill="var(--color-muted-foreground)" aria-hidden="true">{item.zone}</text>
            </g>
          );
        })}
        {guides.map((guide) => {
          const { stroke, dash } = verdict(guide.status);
          return <line key={guide.id} x1={sx(guide.from.z)} y1={sy(guide.from.x)} x2={sx(guide.to.z)} y2={sy(guide.to.x)} stroke={stroke} strokeWidth="0.09" {...(dash === undefined ? {} : { strokeDasharray: dash })} data-status={guide.status} />;
        })}
        {arrows.map((arrow) => (
          <path key={arrow.id} d={path(arrow.points)} fill="none" stroke={arrow.kind === "ball" ? "var(--color-tertiary)" : "var(--color-foreground)"} strokeWidth="0.1" strokeDasharray={arrow.kind === "ball" ? "0.3 0.2" : undefined} markerEnd={`url(#${id}-arrow)`} opacity="0.8" />
        ))}
        {markers.map((marker) => (
          <g key={marker.id} transform={`translate(${sx(marker.z)} ${sy(marker.x)})`}>
            <circle r="0.35" fill="none" stroke="var(--color-primary)" strokeWidth="0.1" />
            <circle r="0.08" fill="var(--color-primary)" />
            {marker.label === undefined ? null : <text y="-0.5" fontSize="0.5" textAnchor="middle" fill="var(--color-foreground)" aria-hidden="true">{marker.label}</text>}
          </g>
        ))}
        {ball?.trail === undefined ? null : <path d={path(ball.trail)} fill="none" stroke="var(--color-tertiary)" strokeWidth="0.06" opacity="0.6" />}
        {players.map((player) => {
          const away = player.team === "away";
          const radius = 0.52;
          return (
            <g key={player.id} transform={`translate(${sx(player.z).toFixed(3)} ${sy(player.x).toFixed(3)})`} data-player={player.id} data-selected={player.selected ? "" : undefined}>
              {player.selected ? <circle r={radius + 0.28} fill="none" stroke="var(--color-primary)" strokeWidth="0.14" /> : null}
              {player.related ? <circle r={radius + 0.2} fill="none" stroke="var(--color-primary)" strokeWidth="0.06" strokeDasharray="0.15 0.12" /> : null}
              {player.facingRad === undefined ? null : <path d={`M0 0L${(Math.sin(player.facingRad) * (radius + 0.5)).toFixed(3)} ${(-Math.cos(player.facingRad) * (radius + 0.5)).toFixed(3)}`} stroke="var(--color-foreground)" strokeWidth="0.1" strokeLinecap="round" />}
              {away ? <rect x={-radius} y={-radius} width={radius * 2} height={radius * 2} rx="0.12" fill="var(--color-tertiary)" stroke="var(--color-foreground)" strokeWidth="0.06" /> : <circle r={radius} fill={player.selected ? "var(--color-primary)" : "var(--color-secondary)"} stroke="var(--color-foreground)" strokeWidth="0.06" />}
              <text y="0.2" fontSize={player.label.length > 2 ? 0.42 : 0.5} fontWeight={player.selected ? 800 : 600} textAnchor="middle" fill="var(--color-background)" style={{ paintOrder: "stroke" }} stroke="var(--color-foreground)" strokeWidth="0.04" aria-hidden="true">{player.label}</text>
            </g>
          );
        })}
        {ball === undefined || !ball.visible ? null : <circle cx={sx(ball.z)} cy={sy(ball.x)} r="0.28" fill="var(--color-background)" stroke="var(--color-foreground)" strokeWidth="0.08" />}
      </svg>
      {zones === undefined ? null : (
        <div role="group" aria-label={zones.legend} className="volleyball-zone-taps" style={{ position: "absolute", inset: 0 }}>
          {zones.items.map((item) => {
            const box = ZONE_BOX[item.zone]!;
            return (
              <button key={item.zone} type="button" aria-pressed={item.selected === true} aria-label={item.label} onClick={() => zones.onPick(item.zone)} className="volleyball-zone-tap" style={{ position: "absolute", left: `${((box.z0 - left) / width) * 100}%`, top: `${((sy(box.x1) - top) / height) * 100}%`, width: `${((box.z1 - box.z0) / width) * 100}%`, height: `${((box.x1 - box.x0) / height) * 100}%` }} />
            );
          })}
        </div>
      )}
      <ul id={`${id}-list`} className="sr-only">
        {players.map((player) => <li key={player.id}>{player.description}</li>)}
      </ul>
      {props.caption === undefined ? null : <figcaption className="sr-only" role="status">{props.caption}</figcaption>}
    </figure>
  );
}
