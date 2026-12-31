/** 🎭️ Style paint: expands every prepared shape into plain `path` items exactly as `📐️style-contract.md` describes, so SVG, PDF, PNG and MP4 frames, the canvas and the React viewer draw a style without knowing it.
 *
 * Solid views paint the swatch of each shape of the rendition by the `StylePaint.fill` of the style: `flat` (one fill), `wash` (translucent layers, each shifted by a seeded jitter, plus a pooled darker edge), `tone` (a screentone: a paper base and a dot screen of ink whose
 * coverage is the darkness of the swatch between paper and ink, mirrored to paper dots on an ink base above 50 %, a pure ink swatch is spot black), `bands` (stepped bands from the swatch to its darker or lighter variant towards the shadow side) and `halftone` (the flat spot colour
 * shifted by `misregisterMm` along the shadow direction from the key line, plus dots of the darker ink whose coverage grows towards the shadow side). Line views fill with the paper of the style and draw the outline alone. The outline is the pens of the preset times `factor` with the
 * `texture` `uniform`, `brush` (one round stroke), `pencil` (two thin passes of broken, seeded stretches) or `glow` (three stacked strokes, wide and faint to thin and full). Dots are clipped to their shape: a dot keeps its radius only as far as it stays inside.
 *
 * Every random choice comes from {@link prng} seeded by {@link seedOf} (asset, style, shape and viewpoint), so a render is bit-identical. Colours are the swatches, the ink and the paper of the style, and the documented variants {@link darker} and {@link lighter} of them.
 * A glazing shape paints its swatch opaque (a translucent glazing would mix colours outside the palette); `outline.roles` leaves roles without a key line in the solid views. Wash shapes of one bone share opaque knock-outs in the paper colour (`knockout:<id>`, painted beneath the lowest shape of the bone), so washes of one bone glaze over each other, stay translucent against the paper and hide the forms of other bones behind them; a swatch with `treated: false` is painted flat; `outline.lineRoles` lists the roles drawn in the line views (a role left out is not drawn at all there: no fill, no outline, no occlusion); and its jitter is capped at `relativeJitter` (default {@link RELATIVE_JITTER}) of the minor extent of the shape. The light azimuth is counter-clockwise from the paper's right; the shadow side is opposite to the light. No filter, no gradient primitive, no per-pixel work: the items per shape are few: a tone is one path of lattice cells filled by a dot screen (SVG `<pattern>`, PDF tiling pattern) plus one compound path of the dots at the edge, which shrink to fit and cannot be part of a screen; a halftone, whose dots differ in size, is one compound dot path. Nothing is ever truncated.
 *
 * @see ../../../🧬️schema/🎭️style/🟦️.ts — `FileStyle`, `StylePaint`
 * @see ../🧩️shapes/🟦️.ts — `Prepared`, `drawHatches`, `outlineRuns`
 * @see ../../../📐️style-contract.md
 */
import type { PlanarViewpoint, Slug } from "../../../🧬️schema/🟦️.ts";
import type { FileStyle } from "../../../🧬️schema/🎭️style/🟦️.ts";
import type { Fill, LayerId, PathCommand, Stroke, Styling } from "../../🔗️contracts/🟦️.ts";
import type { Canvas, Ctx } from "../🧱️canvas/🟦️.ts";
import { type Theme, THEMES, type ThemeColours, luminance, mix } from "../🖍️palette/🟦️.ts";
import { type Prepared, type Shared, ROLE_LAYER, drawHatches } from "../🧩️shapes/🟦️.ts";
import { type Ring, type Run, type Vec, boxOf, circleCommands, commandsOf, pointInside, ringsCommands } from "../📐️geometry/🟦️.ts";
import { StyleError } from "./🚫️error/🟦️.ts";
import * as portable from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧮️math/🎯️portable/🟦️.ts";

/** 🌑️ How far the darker (towards black) and lighter (towards white) variants of a swatch go in bands. */
export const VARIANT = 0.4;

/** 🌒️ How far the halftone ink of a swatch is darkened. */
export const HALFTONE_INK = 0.5;

/** 🟤️ The coverage of the halftone on the shadow edge of a shape. */
export const HALFTONE_MAX_COVERAGE = 0.6;

/** 〰️ The default share of the minor extent of a shape that the jitter of a wash may reach. */
export const RELATIVE_JITTER = 0.04;

/** ⚪️ Dots smaller than this fraction of their radius at the edge of a shape are dropped. */
const MIN_DOT = 0.15;

/** ✏️ The stretch lengths of a broken pencil line in millimetres: drawn between {@link PENCIL.onMm} and gap between {@link PENCIL.gapMm}. */
export const PENCIL = { onMm: [6, 18], gapMm: [0.25, 0.9], passes: 2, widthFactor: 0.5, opacity: 0.75, wobble: 0.4 } as const;

/** 💡️ The three strokes of a glow: width factor and opacity of the wide, medium and thin one. */
export const GLOW = [{ widthFactor: 6, opacity: 0.12 }, { widthFactor: 3, opacity: 0.3 }, { widthFactor: 1, opacity: 1 }] as const;

/** 🪪️ The 32-bit FNV-1a hash of a text, the seed of every stream. */
export function seedOf(text: string): number {
  let h = 2166136261;
  for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619);
  return h >>> 0;
}

/** 🎲️ The mulberry32 stream of a seed: uniform numbers in [0, 1), integer arithmetic only, so every language reproduces it. */
export function prng(seed: number): () => number {
  let a = seed | 0;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** 🌑️ A colour mixed towards black by `f`. */
export const darker = (colour: string, f: number): string => mix(colour, "#000000", f);

/** 🌕️ A colour mixed towards white by `f`. */
export const lighter = (colour: string, f: number): string => mix(colour, "#ffffff", f);

/** 🖍️ The colours a styled drawing uses in a theme: the paper of the style as background, its ink as ink. */
export function styledColours(styling: Styling, theme: Theme): ThemeColours {
  const { paper, ink } = styling.style;
  return { ...THEMES[theme], background: paper[theme], ink: ink[theme], softInk: mix(paper[theme], ink[theme], 0.5) };
}

/** 🧭️ What expanding a shape needs besides the shape: the style, the theme, whether the view is solid and the seed base `asset|style`. */
export type PaintContext = { readonly style: FileStyle; readonly theme: Theme; readonly solid: boolean; readonly viewpoint: PlanarViewpoint; readonly seedBase: string };

/** 🧩️ One plain path item, ready for `Canvas.path`. */
export type PaintItem = { readonly layer: LayerId; readonly id: string; readonly commands: readonly PathCommand[]; readonly stroke?: Stroke; readonly fill?: Fill; readonly bone?: Slug; readonly region?: Slug };

/** 🌑️ The unit direction from a shape away from the light: the shadow side, in paper coordinates (y down). */
export function shadowOf(azimuthDeg: number): Vec {
  const a = (azimuthDeg * Math.PI) / 180;
  return { x: -portable.cos(a), y: portable.sin(a) };
}

const shifted = (rings: readonly Ring[], dx: number, dy: number): Ring[] => rings.map((ring) => ring.map((p) => ({ x: p.x + dx, y: p.y + dy })));

function clipHalfPlane(ring: Ring, n: Vec, c: number): Ring {
  const out: Vec[] = [];
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const a = ring[j]!;
    const b = ring[i]!;
    const da = n.x * a.x + n.y * a.y - c;
    const db = n.x * b.x + n.y * b.y - c;
    if (da >= 0 !== db >= 0) out.push({ x: a.x + ((b.x - a.x) * da) / (da - db), y: a.y + ((b.y - a.y) * da) / (da - db) });
    if (db >= 0) out.push(b);
  }
  return out;
}

function clearance(p: Vec, rings: readonly Ring[]): number {
  let best = Number.POSITIVE_INFINITY;
  for (const ring of rings)
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const a = ring[j]!;
      const b = ring[i]!;
      const dx = b.x - a.x;
      const dy = b.y - a.y;
      const l2 = dx * dx + dy * dy;
      const t = l2 === 0 ? 0 : Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / l2));
      best = Math.min(best, portable.hypot(p.x - (a.x + dx * t), p.y - (a.y + dy * t)));
    }
  return best;
}

/** ⚫️ The dots of a grid (spacing `spacingMm`, rotated by `angleDeg`, anchored at the paper origin) inside the rings: centres with their radius `radius(p)` reduced to the clearance to the edge, so no dot leaves its shape; dots smaller than a sixth of their radius are dropped; no dot is ever dropped for a count: a shape keeps its exact spacing and all its dots form one compound path (one item, many subpaths). */
export function dotsIn(rings: readonly Ring[], spacingMm: number, angleDeg: number, radius: (p: Vec) => number): readonly { readonly at: Vec; readonly r: number }[] {
  const box = boxOf(rings);
  if (box === null || !(spacingMm > 0)) return [];
  const s = spacingMm;
  const theta = (angleDeg * Math.PI) / 180;
  const u = { x: portable.cos(theta), y: -portable.sin(theta) };
  const n = { x: portable.sin(theta), y: portable.cos(theta) };
  const corners = [{ x: box.minX, y: box.minY }, { x: box.maxX, y: box.minY }, { x: box.maxX, y: box.maxY }, { x: box.minX, y: box.maxY }];
  const is = corners.map((c) => c.x * u.x + c.y * u.y);
  const js = corners.map((c) => c.x * n.x + c.y * n.y);
  const out: { at: Vec; r: number }[] = [];
  for (let i = Math.floor(Math.min(...is) / s); i <= Math.ceil(Math.max(...is) / s); i++)
    for (let j = Math.floor(Math.min(...js) / s); j <= Math.ceil(Math.max(...js) / s); j++) {
      const at = { x: u.x * i * s + n.x * j * s, y: u.y * i * s + n.y * j * s };
      if (!pointInside(at, rings)) continue;
      const wanted = radius(at);
      if (!(wanted > 0)) continue;
      const r = Math.min(wanted, clearance(at, rings) - 1e-6);
      if (r >= wanted * MIN_DOT) out.push({ at, r });
    }
  return out;
}

const withinReach = (x: number, y: number, p: { readonly a: number; readonly b: number }, q: { readonly a: number; readonly b: number }, reach: number): boolean => {
  const da = q.a - p.a;
  const db = q.b - p.b;
  const l2 = da * da + db * db;
  const t = l2 === 0 ? 0 : Math.max(0, Math.min(1, ((x - p.a) * da + (y - p.b) * db) / l2));
  return portable.hypot(x - (p.a + da * t), y - (p.b + db * t)) < reach;
};

/** ⚫️ The dots of one constant radius `radius` inside the rings, as {@link dotsIn} places them but without enumerating the interior: `region` is a path of whole lattice cells (rectangles `spacingMm` wide in the rotated lattice, one per run of dots that keep their full radius, equal runs of neighbouring rows merged) that a dot {@link Screen} fills with exactly those dots; `edge` are the dots within reach of the rings (the radius, or the half diagonal of a cell when that is more, so no cell of `region` leaves the shape and the extent of a drawing stays that of its shapes), listed one by one with the radius {@link dotsIn} gives them: shrunk, dropped or full. Every dot of {@link dotsIn} is in exactly one of the two. The work and the output grow with the perimeter and the number of rows, never with the area. */
export function screenIn(rings: readonly Ring[], spacingMm: number, angleDeg: number, radius: number): { readonly region: readonly PathCommand[]; readonly edge: readonly { readonly at: Vec; readonly r: number }[] } {
  const box = boxOf(rings);
  if (box === null || !(spacingMm > 0) || !(radius > 0)) return { region: [], edge: [] };
  const s = spacingMm;
  const theta = (angleDeg * Math.PI) / 180;
  const u = { x: portable.cos(theta), y: -portable.sin(theta) };
  const n = { x: portable.sin(theta), y: portable.cos(theta) };
  const lattice = rings.map((ring) => ring.map((p) => ({ a: p.x * u.x + p.y * u.y, b: p.x * n.x + p.y * n.y })));
  const reach = Math.max(radius, s * Math.SQRT1_2) + 1e-6 + 1e-7;
  const near = new Map<number, Set<number>>();
  let jMin = Number.POSITIVE_INFINITY;
  let jMax = Number.NEGATIVE_INFINITY;
  for (const ring of lattice)
    for (let k = 0, m = ring.length - 1; k < ring.length; m = k++) {
      const p = ring[m]!;
      const q = ring[k]!;
      jMin = Math.min(jMin, Math.floor(Math.min(p.b, q.b) / s));
      jMax = Math.max(jMax, Math.ceil(Math.max(p.b, q.b) / s));
      for (let j = Math.ceil((Math.min(p.b, q.b) - reach) / s); j <= Math.floor((Math.max(p.b, q.b) + reach) / s); j++) {
        const db = q.b - p.b;
        let lo = 0;
        let hi = 1;
        if (Math.abs(db) > 1e-12) {
          const t1 = (j * s - reach - p.b) / db;
          const t2 = (j * s + reach - p.b) / db;
          lo = Math.max(0, Math.min(t1, t2));
          hi = Math.min(1, Math.max(t1, t2));
        } else if (Math.abs(p.b - j * s) > reach) continue;
        if (lo > hi) continue;
        const row = near.get(j) ?? new Set<number>();
        near.set(j, row);
        const a0 = p.a + (q.a - p.a) * lo;
        const a1 = p.a + (q.a - p.a) * hi;
        for (let i = Math.floor((Math.min(a0, a1) - reach) / s); i <= Math.ceil((Math.max(a0, a1) + reach) / s); i++) if (!row.has(i) && withinReach(i * s, j * s, p, q, reach)) row.add(i);
      }
    }
  const at = (i: number, j: number): Vec => ({ x: u.x * i * s + n.x * j * s, y: u.y * i * s + n.y * j * s });
  const edge: { at: Vec; r: number }[] = [];
  const skipped = new Map<number, number[]>();
  for (const [j, row] of near) {
    for (const i of row) {
      const dot = at(i, j);
      if (!pointInside(dot, rings)) continue;
      const r = Math.min(radius, clearance(dot, rings) - 1e-6);
      if (r >= radius * MIN_DOT) edge.push({ at: dot, r });
    }
    skipped.set(j, [...row].sort((x, y) => x - y));
  }
  edge.sort((x, y) => x.at.y - y.at.y || x.at.x - y.at.x);
  const region: PathCommand[] = [];
  const cell = (ia: number, ib: number, ja: number, jb: number): void => {
    const corners = [[ia - 0.5, ja - 0.5], [ib + 0.5, ja - 0.5], [ib + 0.5, jb + 0.5], [ia - 0.5, jb + 0.5]] as const;
    corners.forEach(([i, j], k) => region.push({ op: k === 0 ? "M" : "L", ...at(i, j) }));
    region.push({ op: "Z" });
  };
  let open = new Map<string, { ia: number; ib: number; ja: number }>();
  for (let j = jMin; j <= jMax + 1; j++) {
    const crossings: number[] = [];
    if (j <= jMax)
      for (const ring of lattice)
        for (let k = 0, m = ring.length - 1; k < ring.length; m = k++) {
          const p = ring[m]!;
          const q = ring[k]!;
          if (p.b > j * s !== q.b > j * s) crossings.push(p.a + ((j * s - p.b) * (q.a - p.a)) / (q.b - p.b));
        }
    crossings.sort((x, y) => x - y);
    const gone = skipped.get(j) ?? [];
    const next = new Map<string, { ia: number; ib: number; ja: number }>();
    for (let c = 0; c + 1 < crossings.length; c += 2) {
      let ia = Math.ceil(crossings[c]! / s);
      const last = Math.floor(crossings[c + 1]! / s);
      const holes = gone.filter((i) => i >= ia && i <= last);
      for (const hole of [...holes, last + 1]) {
        if (hole - 1 >= ia) {
          const key = `${ia}:${hole - 1}`;
          next.set(key, open.get(key) ?? { ia, ib: hole - 1, ja: j });
        }
        ia = hole + 1;
      }
    }
    for (const [key, run] of open) if (!next.has(key)) cell(run.ia, run.ib, run.ja, j - 1);
    open = next;
  }
  return { region, edge };
}

const dotCommands = (dots: readonly { readonly at: Vec; readonly r: number }[]): PathCommand[] => dots.flatMap((d) => circleCommands(d.at, d.r));

function identityOf(p: Prepared): { readonly bone: Slug; readonly region?: Slug } {
  return { bone: p.shape.bone, ...(p.shape.region ? { region: p.shape.region } : {}) };
}

/** 🧻️ The opaque paper knock-out under a wash shape (`knockout:<id>`), `null` for a shape that is not washed (line view, glazing, flat or untreated swatch, other paint). {@link drawStyled} paints the knock-outs of all wash shapes of one bone together beneath the lowest shape of that bone, so washes of one bone glaze over each other while forms of other bones behind them stay hidden. */
export function knockoutOf(p: Prepared, c: PaintContext): PaintItem | null {
  const swatch = c.style.swatches[p.shape.swatch ?? ""];
  if (!c.solid || p.shape.role === "glazing" || c.style.paint.fill.kind !== "wash" || swatch === undefined || !swatch.treated) return null;
  return { layer: "fill", id: `knockout:${p.shape.id}`, commands: ringsCommands(p.rings, true), fill: { color: c.style.paper[c.theme] }, ...identityOf(p) };
}

/** 🎨️ The fill items of one shape (with its own knock-out when `own`): in a line view the paper of the style (none for glazing), in a solid view the paint of its swatch. The first item is `shape:<id>`, later ones follow it in the fill layer so shapes of higher z paint over them. */
export function fillItems(p: Prepared, c: PaintContext, own = true): readonly PaintItem[] {
  const glaze = p.shape.role === "glazing";
  const identity = identityOf(p);
  const item = (id: string, commands: readonly PathCommand[], fill: Fill | undefined, stroke?: Stroke): PaintItem => ({ layer: "fill", id, commands, ...(fill === undefined ? {} : { fill }), ...(stroke === undefined ? {} : { stroke }), ...identity });
  const rings = ringsCommands(p.rings, true);
  const paper = c.style.paper[c.theme];
  if (!c.solid) return glaze ? [] : [item(`shape:${p.shape.id}`, rings, { color: paper })];
  const swatch = c.style.swatches[p.shape.swatch ?? ""];
  if (swatch === undefined) throw new StyleError("style-swatch-unknown", c.style.id, `"${p.shape.swatch ?? ""}" (shape "${p.shape.id}")`);
  const colour = swatch[c.theme];
  const ink = c.style.ink[c.theme];
  const paint = c.style.paint;
  const rand = prng(seedOf(`${c.seedBase}|${p.shape.id}|${c.viewpoint}`));
  const base = item(`shape:${p.shape.id}`, rings, { color: colour });
  if (glaze || paint.fill.kind === "flat" || !swatch.treated) return [base];
  const fill = paint.fill;
  switch (fill.kind) {
    case "wash": {
      const layers = Math.max(1, Math.round(fill.layers));
      const reach = Math.min(fill.offsetMm, (fill.relativeJitter ?? RELATIVE_JITTER) * Math.min(p.box.maxX - p.box.minX, p.box.maxY - p.box.minY));
      const washes = Array.from({ length: layers }, (_, i) => {
        const dx = (rand() * 2 - 1) * reach;
        const dy = (rand() * 2 - 1) * reach;
        return item(i === 0 ? `shape:${p.shape.id}` : `wash:${p.shape.id}:${i}`, ringsCommands(shifted(p.rings, dx, dy), true), { color: colour, opacity: fill.opacity });
      });
      const edge = item(`edge:${p.shape.id}`, rings, undefined, { color: darker(colour, fill.edgeDarken), widthMm: Math.max(0.08, p.weightMm * 0.8), opacity: 0.55, cap: "round", join: "round" });
      return [...(own ? [item(`knockout:${p.shape.id}`, rings, { color: c.style.paper[c.theme] })] : []), ...washes, edge];
    }
    case "tone": {
      const span = luminance(ink) - luminance(paper);
      const coverage = Math.abs(span) < 1e-9 ? 0 : Math.max(0, Math.min(1, (luminance(colour) - luminance(paper)) / span));
      if (coverage < 0.03) return [item(`shape:${p.shape.id}`, rings, { color: paper })];
      if (coverage > 0.97) return [item(`shape:${p.shape.id}`, rings, { color: ink })];
      const negative = coverage > 0.5;
      const area = negative ? 1 - coverage : coverage;
      const r = fill.spacingMm * Math.sqrt(area / Math.PI);
      const radius = Math.min(r, fill.dotMm / 2);
      const { region, edge } = screenIn(p.rings, fill.spacingMm, fill.angleDeg, radius);
      const dotColor = negative ? paper : ink;
      return [
        item(`shape:${p.shape.id}`, rings, { color: negative ? ink : paper }),
        ...(region.length === 0 ? [] : [item(`tone:${p.shape.id}`, region, { color: dotColor, screen: { spacingMm: fill.spacingMm, angleDeg: fill.angleDeg, radiusMm: radius, origin: { x: 0, y: 0 } } })]),
        ...(edge.length === 0 ? [] : [item(`tone-edge:${p.shape.id}`, dotCommands(edge), { color: dotColor })]),
      ];
    }
    case "bands": {
      const shadow = shadowOf(paint.light.azimuthDeg);
      const box = p.box;
      const along = [{ x: box.minX, y: box.minY }, { x: box.maxX, y: box.minY }, { x: box.maxX, y: box.maxY }, { x: box.minX, y: box.maxY }].map((q) => q.x * shadow.x + q.y * shadow.y);
      const low = Math.min(...along);
      const width = (Math.max(...along) - low) / Math.max(1, fill.steps);
      const variant = fill.direction === "darker" ? darker(colour, VARIANT) : lighter(colour, VARIANT);
      const out: PaintItem[] = [base];
      for (let k = 1; k < fill.steps; k++) {
        const rings = p.rings.map((ring) => clipHalfPlane(ring, shadow, low + k * width)).filter((ring) => ring.length >= 3);
        if (rings.length > 0) out.push(item(`band:${p.shape.id}:${k}`, ringsCommands(rings, true), { color: mix(colour, variant, k / (fill.steps - 1)) }));
      }
      return out;
    }
    case "halftone": {
      const shadow = shadowOf(paint.light.azimuthDeg);
      const moved = shifted(p.rings, shadow.x * fill.misregisterMm, shadow.y * fill.misregisterMm);
      const box = boxOf(moved)!;
      const centre = { x: (box.minX + box.maxX) / 2, y: (box.minY + box.maxY) / 2 };
      const reach = Math.max(1e-6, (Math.abs(shadow.x) * (box.maxX - box.minX) + Math.abs(shadow.y) * (box.maxY - box.minY)) / 2);
      const dots = dotsIn(moved, fill.spacingMm, fill.angleDeg, (q) => {
        const coverage = Math.max(0, ((q.x - centre.x) * shadow.x + (q.y - centre.y) * shadow.y) / reach) * HALFTONE_MAX_COVERAGE;
        return coverage < 0.02 ? 0 : fill.spacingMm * Math.sqrt(coverage / Math.PI);
      });
      return [item(`shape:${p.shape.id}`, ringsCommands(moved, true), { color: colour }), ...(dots.length === 0 ? [] : [item(`halftone:${p.shape.id}`, dotCommands(dots), { color: darker(colour, HALFTONE_INK) })])];
    }
  }
}

function pieces(points: readonly Vec[], rand: () => number): Vec[][] {
  const out: Vec[][] = [];
  const on = (): number => PENCIL.onMm[0] + rand() * (PENCIL.onMm[1] - PENCIL.onMm[0]);
  const gap = (): number => PENCIL.gapMm[0] + rand() * (PENCIL.gapMm[1] - PENCIL.gapMm[0]);
  let current: Vec[] | null = [points[0]!];
  let left = on();
  for (let i = 0; i + 1 < points.length; i++) {
    const a = points[i]!;
    const b = points[i + 1]!;
    const length = portable.hypot(b.x - a.x, b.y - a.y);
    let at = 0;
    while (length - at > left) {
      at += left;
      const q = { x: a.x + ((b.x - a.x) * at) / length, y: a.y + ((b.y - a.y) * at) / length };
      if (current !== null) {
        current.push(q);
        out.push(current);
        current = null;
        left = gap();
      } else {
        current = [q];
        left = on();
      }
    }
    left -= length - at;
    current?.push(b);
  }
  if (current !== null && current.length > 1) out.push(current);
  return out.filter((piece) => piece.length > 1);
}

/** 🖊️ The outline items of one visible run of a shape: the pens of the preset times `factor` as `uniform`, `brush`, `pencil` or `glow`. `n` is the run index of the shape, the first item of a run is `outline:<id>:<n>`. The roles of a style say whose surfaces get a key line; an unfilled body, a twig too thin for a surface, is a line itself and always drawn. */
export function outlineItems(p: Prepared, run: Run, n: number, c: PaintContext): readonly PaintItem[] {
  const o = c.style.paint.outline;
  const width = p.weightMm * o.factor;
  const roles = c.solid ? o.roles : o.lineRoles;
  const line = p.shape.role === "body" && !p.shape.filled;
  if (!(width > 0) || (roles !== undefined && !line && !roles.includes(p.shape.role))) return [];
  const layer = ROLE_LAYER[p.shape.role];
  const accent = p.shape.filled ? undefined : c.style.swatches[p.shape.swatch ?? ""];
  const color = accent === undefined ? c.style.ink[c.theme] : accent[c.theme];
  const identity = identityOf(p);
  const points = run.closed ? [...run.points, run.points[0]!] : run.points;
  const base = { cap: o.cap, join: o.join } as const;
  const item = (id: string, commands: readonly PathCommand[], stroke: Stroke): PaintItem => ({ layer, id, commands, stroke, ...identity });
  const id = `outline:${p.shape.id}:${n}`;
  switch (o.texture) {
    case "uniform":
    case "brush":
      return [item(id, commandsOf(run.points, run.closed), { color, widthMm: width, ...base })];
    case "glow": {
      const path = commandsOf(run.points, run.closed);
      return GLOW.map((g, i) => item(i === GLOW.length - 1 ? id : `outline-glow:${p.shape.id}:${n}:${i}`, path, { color, widthMm: width * g.widthFactor, opacity: g.opacity, ...base }));
    }
    case "pencil": {
      const rand = prng(seedOf(`${c.seedBase}|${p.shape.id}|${c.viewpoint}|outline|${n}`));
      const out: PaintItem[] = [];
      for (let pass = 0; pass < PENCIL.passes; pass++) {
        const wobble = width * PENCIL.wobble;
        const drawn = points.map((q) => ({ x: q.x + (rand() * 2 - 1) * wobble, y: q.y + (rand() * 2 - 1) * wobble }));
        const stroke: Stroke = { color, widthMm: width * PENCIL.widthFactor, opacity: PENCIL.opacity, ...base };
        pieces(drawn, rand).forEach((piece, k) => out.push(item(pass === 0 && k === 0 ? id : `outline:${p.shape.id}:${n}:${pass}:${k}`, commandsOf(piece, false), stroke)));
      }
      return out;
    }
  }
}

/** 🖌️ Paints the prepared shapes of a graphic view in a style: the fills of {@link fillItems} in z order, the hatches of the style, then the visible outline runs (hidden lines removed, every shape outlined) in the style outline. */
export function drawStyled(canvas: Canvas, ctx: Ctx, all: readonly Prepared[], shared: Shared, styling: Styling, viewpoint: PlanarViewpoint): void {
  const lineRoles = styling.style.paint.outline.lineRoles;
  const shapes = ctx.options.view.endsWith("-solid") || lineRoles === undefined ? all : all.filter((p) => lineRoles.includes(p.shape.role));
  const context: PaintContext = { style: styling.style, theme: ctx.theme, solid: ctx.options.view.endsWith("-solid"), viewpoint, seedBase: `${ctx.state.asset.id}|${styling.style.id}` };
  const put = ({ layer, id, commands, ...rest }: PaintItem): void => canvas.path(layer, id, commands, rest);
  const groups = new Map<Slug, PaintItem[]>();
  for (const p of shapes) {
    const knockout = p.closed && p.shape.filled ? knockoutOf(p, context) : null;
    if (knockout !== null) groups.set(p.shape.bone, [...(groups.get(p.shape.bone) ?? []), knockout]);
  }
  for (const p of shapes) {
    if (!(p.closed && p.shape.filled)) continue;
    for (const knockout of groups.get(p.shape.bone) ?? []) put(knockout);
    groups.delete(p.shape.bone);
    for (const painted of fillItems(p, context, false)) put(painted);
  }
  drawHatches(canvas, ctx, shapes, shared);
  for (const { p, run, n } of shared.runs(shapes, true)) for (const painted of outlineItems(p, run, n, context)) put(painted);
}
