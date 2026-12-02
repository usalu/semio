/** 🖼️ The top-down tactics board: a {@link Snapshot} becomes accessible SVG markup (court, numbered zones, players as labelled discs, movement arrows, ball path, overlap helper lines).
 *
 * Drawing space: user units are metres of the court; our side (`x < 0`) is at the bottom, the net a horizontal line, a player's right (`+z`) is the right of the picture, so the board reads as seen from behind our baseline.
 * Accessible: the root is `role="img"` with `<title>` and `<desc>`, every player, marker, arrow and guide has its own `<title>` and `aria-label`; teams differ by shape (home discs, away rounded squares) and not by colour alone; the selected player has a thick double ring; text keeps a halo for contrast. No text is built in: every string comes from {@link Scene2dTexts}.
 * Colours are CSS custom properties (`--vb-home`, `--vb-away`, ...) with light defaults, so a page themes the board (dark mode, high contrast) without touching this code.
 * Deterministic: equal snapshot and options give equal markup (numbers are rounded to millimetres), which the golden tests pin.
 *
 * @see ../../🧬️schema/🎬️timeline/🟦️.ts
 * @see ../../🧪️tests/🖼️scene2d/🟦️.ts */
import type { Arrow, Guide, Marker, PlayerState, Snapshot, Vec3 } from "../../🧬️schema/🎬️timeline/🟦️.ts";
import { COURTS, type CourtSpec } from "../🎥️camera/🟦️.ts";

/** 🌐️ Every string of the board, resolved by the caller in the reader's language. */
export interface Scene2dTexts {
  readonly title: string;
  readonly description: string;
  role(role: string): string;
  player(player: PlayerState): string;
  zone(zone: number): string;
  label(key: string): string;
  ball(heightM: number): string;
  net: string;
}

/** ⚙️ How to draw. */
export interface Scene2dOptions {
  readonly texts: Scene2dTexts;
  readonly court?: CourtSpec;
  readonly zones?: "home" | "both" | "none";
  readonly paddingM?: number;
  readonly idPrefix?: string;
  readonly lang?: string;
}

const n = (v: number): string => {
  const r = Math.round(v * 1000) / 1000;
  return String(Object.is(r, -0) ? 0 : r);
};
const esc = (s: string): string => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const px = (p: Vec3): string => `${n(p.z)},${n(-p.x)}`;
const points = (list: readonly Vec3[]): string => list.map(px).join(" ");

const STYLE = `.vb-t{font-family:system-ui,sans-serif;text-anchor:middle;dominant-baseline:central;paint-order:stroke;stroke:var(--vb-halo,#fff);stroke-width:.12;stroke-linejoin:round}`;

/** 🔢️ The centres of the six zones of the home side, numbered as in the rules: 1 back right, 2 front right, 3 front middle, 4 front left, 5 back left, 6 back middle (right is `+z`). */
export function zoneCentres(court: CourtSpec): readonly { readonly zone: number; readonly x: number; readonly z: number }[] {
  const attack = court.lengthM / 6, front = -attack / 2, back = -(court.lengthM / 2 + attack) / 2, w = court.widthM / 3;
  return [{ zone: 1, x: back, z: w }, { zone: 2, x: front, z: w }, { zone: 3, x: front, z: 0 }, { zone: 4, x: front, z: -w }, { zone: 5, x: back, z: -w }, { zone: 6, x: back, z: 0 }];
}

const line = (x1: number, y1: number, x2: number, y2: number, cls: string, extra = ""): string => `<line class="${cls}" x1="${n(x1)}" y1="${n(y1)}" x2="${n(x2)}" y2="${n(y2)}"${extra}/>`;

function courtMarkup(court: CourtSpec, snapshot: Snapshot, o: Scene2dOptions, id: (s: string) => string): string {
  const L = court.lengthM, W = court.widthM, hl = L / 2, hw = W / 2, beach = snapshot.discipline === "beach";
  const out: string[] = [];
  out.push(`<rect x="${n(-hw - 3)}" y="${n(-hl - 3)}" width="${n(W + 6)}" height="${n(L + 6)}" style="fill:var(--vb-free,#c9d7e3)"/>`);
  out.push(`<rect x="${n(-hw)}" y="${n(-hl)}" width="${n(W)}" height="${n(L)}" style="fill:var(--vb-floor,${beach ? "#ecd6a0" : "#e0a15e"})" stroke="var(--vb-line,#fff)" stroke-width=".05"/>`);
  if (!beach) for (const y of [-L / 6, L / 6]) out.push(line(-hw, y, hw, y, "vb-attack", ` style="stroke:var(--vb-line,#fff)" stroke-width=".05"`));
  const mode = o.zones ?? (beach ? "none" : "home");
  if (mode !== "none") {
    for (const c of zoneCentres(court)) {
      out.push(`<text class="vb-t vb-zone" x="${n(c.z)}" y="${n(-c.x)}" font-size="1.1" style="fill:var(--vb-zone,#8a5a24)" stroke-width="0" aria-label="${esc(o.texts.zone(c.zone))}">${c.zone}</text>`);
      if (mode === "both") out.push(`<text class="vb-t vb-zone" x="${n(-c.z)}" y="${n(c.x)}" font-size="1.1" style="fill:var(--vb-zone,#8a5a24)" stroke-width="0" aria-label="${esc(o.texts.zone(c.zone))}">${c.zone}</text>`);
    }
  }
  out.push(`<g id="${id("net")}" role="img" aria-label="${esc(o.texts.net)}"><title>${esc(o.texts.net)}</title><line x1="${n(-hw - 0.5)}" y1="0" x2="${n(hw + 0.5)}" y2="0" style="stroke:var(--vb-net,#222)" stroke-width=".1"/><circle cx="${n(-hw - 0.5)}" cy="0" r=".12" style="fill:var(--vb-net,#222)"/><circle cx="${n(hw + 0.5)}" cy="0" r=".12" style="fill:var(--vb-net,#222)"/></g>`);
  return out.join("");
}

function playerMarkup(p: PlayerState, o: Scene2dOptions, id: (s: string) => string): string {
  const r = 0.46, label = o.texts.player(p), selected = p.highlight === "selected", related = p.highlight === "related", home = p.team === "home";
  const x = n(p.position.z), y = n(-p.position.x), fx = Math.sin(p.facingRad) * (r + 0.28), fy = -Math.cos(p.facingRad) * (r + 0.28);
  const fill = home ? "var(--vb-home,#1d5fd1)" : "var(--vb-away,#c2410c)";
  const body = home ? `<circle r="${r}" style="fill:${fill}" stroke="var(--vb-ink,#111)" stroke-width=".06"/>` : `<rect x="${n(-r)}" y="${n(-r)}" width="${n(2 * r)}" height="${n(2 * r)}" rx=".14" style="fill:${fill}" stroke="var(--vb-ink,#111)" stroke-width=".06"/>`;
  const ring = selected ? `<circle r="${n(r + 0.3)}" fill="none" style="stroke:var(--vb-select,#f5b301)" stroke-width=".16"/><circle r="${n(r + 0.14)}" fill="none" style="stroke:var(--vb-ink,#111)" stroke-width=".05"/>` : related ? `<circle r="${n(r + 0.2)}" fill="none" style="stroke:var(--vb-select,#f5b301)" stroke-width=".07" stroke-dasharray=".18 .12"/>` : "";
  const heading = `<polygon points="${n(fx + Math.cos(p.facingRad) * 0.2)},${n(fy + Math.sin(p.facingRad) * 0.2)} ${n(fx - Math.cos(p.facingRad) * 0.2)},${n(fy - Math.sin(p.facingRad) * 0.2)} ${n(Math.sin(p.facingRad) * (r + 0.62))},${n(-Math.cos(p.facingRad) * (r + 0.62))}" style="fill:var(--vb-ink,#111)"/>`;
  return `<g id="${id(`player-${p.id}`)}" class="vb-player vb-${p.team}${selected ? " vb-selected" : ""}" role="img" aria-label="${esc(label)}" transform="translate(${x} ${y})"><title>${esc(label)}</title>${ring}${body}${heading}<text class="vb-t" font-size=".5" font-weight="700" style="fill:#fff;stroke:${fill}" stroke-width=".1">${esc(o.texts.role(p.role))}</text></g>`;
}

function arrowMarkup(a: Arrow, o: Scene2dOptions, id: (s: string) => string): string {
  const label = a.labelKey ? o.texts.label(a.labelKey) : a.id;
  const ball = a.kind === "ball", overlap = a.kind === "overlap";
  const style = ball ? "var(--vb-ball-path,#7c3aed)" : overlap ? "var(--vb-fault,#b91c1c)" : "var(--vb-move,#047857)";
  const dash = ball ? ` stroke-dasharray=".35 .22"` : "";
  const end = a.points[a.points.length - 1]!, from = a.points[a.points.length - 2]!, dx = end.z - from.z, dy = -(end.x - from.x), l = Math.hypot(dx, dy) || 1, ux = dx / l, uy = dy / l, k = ball ? 0.35 : 0.5;
  const head = `${n(end.z)},${n(-end.x)} ${n(end.z - ux * k - uy * k * 0.5)},${n(-end.x - uy * k + ux * k * 0.5)} ${n(end.z - ux * k + uy * k * 0.5)},${n(-end.x - uy * k - ux * k * 0.5)}`;
  return `<g id="${id(`arrow-${a.id}`)}" class="vb-arrow vb-${a.kind}" role="img" aria-label="${esc(label)}"><title>${esc(label)}</title><polyline points="${points(a.points)}" fill="none" style="stroke:${style}" stroke-width="${ball ? 0.09 : 0.14}" stroke-linecap="round" stroke-linejoin="round"${dash}/><polygon points="${head}" style="fill:${style}"/></g>`;
}

function guideMarkup(g: Guide, o: Scene2dOptions, id: (s: string) => string): string {
  const label = g.labelKey ? o.texts.label(g.labelKey) : g.id;
  const colour = g.status === "ok" ? "var(--vb-ok,#15803d)" : g.status === "fault" ? "var(--vb-fault,#b91c1c)" : "var(--vb-info,#475569)";
  return `<g id="${id(`guide-${g.id}`)}" class="vb-guide vb-${g.kind} vb-${g.status}" role="img" aria-label="${esc(label)}"><title>${esc(label)}</title><line x1="${n(g.from.z)}" y1="${n(-g.from.x)}" x2="${n(g.to.z)}" y2="${n(-g.to.x)}" style="stroke:${colour}" stroke-width=".08" stroke-dasharray="${g.status === "fault" ? ".3 .15" : ".12 .12"}"/></g>`;
}

function markerMarkup(m: Marker, o: Scene2dOptions, id: (s: string) => string): string {
  const label = m.labelKey ? o.texts.label(m.labelKey) : m.id, x = n(m.position.z), y = n(-m.position.x), c = "var(--vb-select,#f5b301)";
  const shape = m.kind === "target" ? `<circle r=".5" fill="none" style="stroke:${c}" stroke-width=".12"/><circle r=".16" style="fill:${c}"/><path d="M-.75 0H-.35M.35 0H.75M0 -.75V-.35M0 .35V.75" style="stroke:${c}" stroke-width=".1"/>` : m.kind === "serve-spot" ? `<rect x="-.3" y="-.3" width=".6" height=".6" fill="none" style="stroke:${c}" stroke-width=".12"/>` : m.kind === "landing" ? `<path d="M-.35 -.35L.35 .35M.35 -.35L-.35 .35" style="stroke:var(--vb-fault,#b91c1c)" stroke-width=".14"/>` : `<circle r=".2" style="fill:var(--vb-info,#475569)"/>`;
  return `<g id="${id(`marker-${m.id}`)}" class="vb-marker vb-${m.kind}" role="img" aria-label="${esc(label)}" transform="translate(${x} ${y})"><title>${esc(label)}</title>${shape}</g>`;
}

/** 🖼️ The SVG markup of `snapshot`. Layers, bottom to top: court, helper lines, movement arrows, markers, ball trail and path, players, ball. */
export function renderSceneSvg(snapshot: Snapshot, options: Scene2dOptions): string {
  const court = options.court ?? COURTS[snapshot.discipline], pad = options.paddingM ?? 2.2, prefix = options.idPrefix ?? "vb";
  const id = (s: string): string => `${prefix}-${s}`;
  const w = court.widthM + 2 * pad, h = court.lengthM + 2 * pad, ball = snapshot.ball, texts = options.texts;
  const parts: string[] = [];
  parts.push(`<svg xmlns="http://www.w3.org/2000/svg" class="vb-board" viewBox="${n(-w / 2)} ${n(-h / 2)} ${n(w)} ${n(h)}" role="img" aria-labelledby="${id("title")} ${id("desc")}"${options.lang ? ` lang="${esc(options.lang)}"` : ""} preserveAspectRatio="xMidYMid meet">`);
  parts.push(`<title id="${id("title")}">${esc(texts.title)}</title><desc id="${id("desc")}">${esc(texts.description)}</desc>`);
  parts.push(`<defs><style>${STYLE}</style></defs>`);
  parts.push(courtMarkup(court, snapshot, options, id));
  parts.push(`<g class="vb-guides">${snapshot.guides.map((g) => guideMarkup(g, options, id)).join("")}</g>`);
  parts.push(`<g class="vb-arrows">${snapshot.arrows.map((a) => arrowMarkup(a, options, id)).join("")}</g>`);
  parts.push(`<g class="vb-markers">${snapshot.markers.map((m) => markerMarkup(m, options, id)).join("")}</g>`);
  if (ball.visible && ball.trail.length > 0) parts.push(`<polyline class="vb-trail" points="${points([ball.position, ...ball.trail])}" fill="none" style="stroke:var(--vb-ball-path,#7c3aed)" stroke-opacity=".55" stroke-width=".12" stroke-linecap="round" aria-hidden="true"/>`);
  parts.push(`<g class="vb-players">${snapshot.players.map((p) => playerMarkup(p, options, id)).join("")}</g>`);
  if (ball.visible) {
    const r = 0.2 + Math.max(ball.position.y, 0) * 0.02, label = texts.ball(ball.position.y);
    parts.push(`<g id="${id("ball")}" class="vb-ball" role="img" aria-label="${esc(label)}" transform="translate(${n(ball.position.z)} ${n(-ball.position.x)})"><title>${esc(label)}</title><circle r="${n(r)}" style="fill:var(--vb-ball,#fff)" stroke="var(--vb-ink,#111)" stroke-width=".07"/><path d="M${n(-r)} 0Q0 ${n(-r * 0.6)} ${n(r)} 0M0 ${n(-r)}Q${n(r * 0.6)} 0 0 ${n(r)}" fill="none" style="stroke:var(--vb-ink,#111)" stroke-width=".04"/></g>`);
  }
  parts.push("</svg>");
  return parts.join("");
}
