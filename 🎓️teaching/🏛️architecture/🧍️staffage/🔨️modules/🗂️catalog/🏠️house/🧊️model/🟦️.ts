/** 🧊️ The model rules of a house: what the layout states is compared with the solids of `volumes[50].body` and `volumes[100].body` by rays and point tests.
 *
 * Openings are open, outer walls are closed, every room has a floor and a roof, stairs rise in their stated steps with headroom, every reachable drop is guarded, no solid floats and the floor plans draw the openings of the layout.
 *
 * @see ./🔦️scene/🟦️.ts — rays against the posed solids
 * The fast validator of the authoring ticket reports them; `validateAsset` and the catalog build do not yet.
 *
 * @see ../../../../🧪️tests/🏠️house-model/🥒️.feature — the scenarios
 */
import type { Asset, Layout, LayoutOpening, LayoutRoom, ScaleDenominator, Shape, Stair, Storey, VolumeSolid } from "../../../../🧬️schema/🟦️.ts";
import { evaluate } from "../../../🧮️evaluation/🟦️.ts";
import { posedFrames } from "../../../🧊️volume/🥽️posed/🟦️.ts";
import type { Issue } from "../../🟦️.ts";
import { groupGap, partsOf, touchingGroups } from "../../🧊️volumes/🔗️connected/🟦️.ts";
import { worldSolids } from "../../🧊️volumes/🌓️silhouette/🟦️.ts";
import { boundaryDistance, bounds, inside, point, type Ring } from "../🗺️layout/📐️geometry/🟦️.ts";
import { runsOf, sceneOf, type Body, type Scene, type Span, type Vec } from "./🔦️scene/🟦️.ts";

/** 🏷️ The ids of the issue codes of the model rules, in rule order. */
export const MODEL_CODES = ["house-model-opening", "house-model-wall", "house-model-floor", "house-model-ceiling", "house-model-stair", "house-model-guard", "house-model-support", "house-model-drawing"] as const;

/** 🟢️ The codes the validator reports; a code is listed only while it is reliable on every house. The guard rule judges the finest body, whose nets and railings are not thinned out. */
export const LIVE_CODES: readonly (typeof MODEL_CODES)[number][] = MODEL_CODES;

/** 🔬️ The scales whose bodies are judged. */
export const MODEL_SCALES = [50, 100] as const;

const LEAF_MAX_M = 0.11;
const WALL_MIN_M = 0.06;
const OUTWARD_M = 0.6;
const INWARD_M = 0.03;
const OPENING_BLOCKED_SHARE = 0.4;
const WALL_STEP_M = 0.2;
const SURFACE_STEP_M = 0.35;
const SURFACE_INSET_M = 0.12;
const FLOOR_TOLERANCE_M = 0.03;
const THRESHOLD_STEP_M = 0.15;
const VOID_M = 4;
const CEILING_FROM_M = 1.9;
const STAIR_STEP_M = 0.03;
const STAIR_TOLERANCE_M = 0.01;
const HEADROOM_M = 2;
const WALK_CELL_M = 0.1;
const WALK_STEP_M = 0.2;
const WALK_MARGIN_M = 4;
const BODY_M = 1.7;
const DROP_M = 1;
const GUARD_M = 1;
const SHOULDER_M = 0.14;
const NET_REACH_M = 0.65;
const GUARD_GAP_M = 0.12;
const TOUCH_M = 0.002;
const HAIR = 0.000137;
const CLIMB_M = 1;
const CLIMB_REACH = 3;
const USABLE_CELLS = 6;
const LEVEL_TOLERANCE_M = 0.02;
const SITE_MARGIN_M = 1;
const FURNITURE_M = 1.2;

const OPEN_AIR: readonly string[] = ["loggia", "terrace"];
const LIFT = /^lift(-|$)/;

/** 🚰️ The two ends of a pipe solid of the body in the frame of {@link Body}, with the radius there. */
export type PipeEnd = { readonly solid: string; readonly at: Vec; readonly radiusM: number };

/** ✏️ What one floor plan draws as wall in section and as pane, as closed outlines in plan coordinates. */
export type Plan = { readonly id: string; readonly storey: string; readonly cutM: number; readonly walls: readonly Ring[]; readonly panes: readonly { readonly id: string; readonly ring: Ring; readonly cut: boolean }[] };

/** 🧱️ One scale of a house as the rules judge it. */
export type ModelBody = { readonly scale: number; readonly solids: readonly Body[]; readonly pipes: readonly string[]; readonly pipeEnds: readonly PipeEnd[]; readonly plans: readonly Plan[] };

/** 🏠️ The layout of a house as the model rules read it. */
export type ModelHouse = { readonly storeys: readonly Storey[]; readonly stairs: readonly Stair[] };

type XY = readonly [number, number];
type Finding = { readonly code: (typeof MODEL_CODES)[number]; readonly key: string; readonly scale: number; readonly en: string; readonly de: string; readonly data?: Issue["data"] };
type Add = (code: (typeof MODEL_CODES)[number], key: string, en: string, de: string, data?: Issue["data"]) => void;
type Room = LayoutRoom & { readonly ring: Ring };
type Level = { readonly storey: Storey; readonly layout: Layout; readonly rooms: readonly Room[] };
type Context = { readonly house: ModelHouse; readonly levels: readonly Level[]; readonly body: ModelBody; readonly scene: Scene; readonly add: Add };

const de = (value: number, digits = 2): string => value.toFixed(digits).replace(".", ",");
const en = (value: number, digits = 2): string => value.toFixed(digits);
const at = ([x, y]: XY, separator = ", "): string => `(${x.toFixed(2)}${separator}${y.toFixed(2)})`;
const atDe = (p: XY): string => at(p, "; ").replaceAll(".", ",");
const isGlazing = (solid: Body): boolean => solid.role === "glazing" || /glass|glazing/.test(solid.material ?? "");
const isNet = (solid: Body): boolean => /(^|-)net(-|$)/.test(solid.material ?? "");
const isGround = (solid: Body): boolean => solid.role === "ground";
const contains = (p: XY, ring: Ring): boolean => inside({ x: p[0], y: p[1] }, ring);

type Frame = { readonly a: XY; readonly u: XY; readonly n: XY; readonly length: number };

function frameOf(line: readonly (readonly number[])[]): Frame {
  const [a, b] = line as unknown as [XY, XY];
  const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const u: XY = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
  return { a, u, n: [-u[1], u[0]], length };
}

const along = (frame: Frame, s: number, w: number): XY => [frame.a[0] + frame.u[0] * s + frame.n[0] * w, frame.a[1] + frame.u[1] * s + frame.n[1] * w];

/** 🚪️ The offset from the line of the nearest point of the room across the wall, `undefined` when no room face lies within reach. */
function faceOf(frame: Frame, ring: Ring): number | undefined {
  for (let k = 0; k <= 70; k++)
    for (const w of [k / 100 + HAIR, -k / 100 - HAIR]) if (contains(along(frame, frame.length / 2, w), ring)) return w;
  return undefined;
}

const solidNames = (solids: readonly Body[]): string => [...new Set(solids.map((solid) => solid.id))].slice(0, 3).join(", ");

function openingRule({ levels, scene, add }: Context): void {
  for (const level of levels) {
    for (const opening of level.layout.openings as readonly LayoutOpening[]) {
      const frame = frameOf(opening.line);
      const faces = opening.between.flatMap((side) => {
        const room = level.rooms.find((item) => item.id === side);
        const face = room === undefined ? undefined : faceOf(frame, room.ring);
        return face === undefined ? [] : [face];
      });
      if (faces.length === 0 || opening.headM <= (opening.sillM ?? 0)) continue;
      const first = faces[0]!;
      const sign = faces.length > 1 ? Math.sign(first - faces[1]!) || 1 : Math.sign(first) || (contains(along(frame, frame.length / 2, 0.02), level.rooms.find((item) => opening.between.includes(item.id))!.ring) ? 1 : -1);
      const from = first + sign * INWARD_M;
      const to = faces.length > 1 ? faces[1]! - sign * INWARD_M : first - sign * OUTWARD_M;
      const sill = opening.sillM ?? 0;
      const walked = opening.kind !== "window";
      const heights = walked ? [sill + 0.1, sill + 0.45, sill + 0.9, sill + 1.45, opening.headM - 0.15] : [0.2, 0.35, 0.5, 0.65, 0.8].map((share) => sill + share * (opening.headM - sill));
      const blockers = new Set<Body>();
      let blocked = 0, total = 0, thickest = 0, row: number | undefined;
      for (const height of heights) {
        let rowBlocked = 0;
        for (const share of [0.15, 0.3, 0.5, 0.7, 0.85]) {
          const y = level.storey.floorLevelM + height;
          const p = along(frame, share * frame.length + HAIR, from);
          const q = along(frame, share * frame.length + HAIR, to);
          const spans = scene.spans([p[0], y, p[1]], [q[0], y, q[1]], (solid) => opening.kind === "passage" || !isGlazing(solid));
          const run = runsOf(spans).find((item) => item.to - item.from > (opening.kind === "passage" ? 0.005 : LEAF_MAX_M));
          total++;
          if (run === undefined) continue;
          blocked++;
          rowBlocked++;
          thickest = Math.max(thickest, run.to - run.from);
          run.solids.forEach((solid) => blockers.add(solid));
        }
        if (walked && rowBlocked === 5) row ??= height;
      }
      if (blocked / total < OPENING_BLOCKED_SHARE && row === undefined) continue;
      const middle = along(frame, frame.length / 2, 0);
      const names = solidNames([...blockers]);
      add("house-model-opening", `${level.storey.id}/${opening.id}`,
        `Opening "${opening.id}" of ${level.storey.id} at ${at(middle)} is not open in the body: ${blocked} of ${total} rays across it meet ${names} (up to ${en(thickest)} m thick)${row === undefined ? "" : `, the whole width at ${en(row)} m above the floor`}.`,
        `Öffnung "${opening.id}" in ${level.storey.id} bei ${atDe(middle)} ist im Körper nicht offen: ${blocked} von ${total} Strahlen treffen ${names} (bis ${de(thickest)} m dick)${row === undefined ? "" : `, auf ganzer Breite ${de(row)} m über dem Boden`}.`,
        { blocked, rays: total, thicknessM: thickest });
    }
  }
}

function outward(a: XY, b: XY): XY {
  const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
  return [(b[1] - a[1]) / length, -(b[0] - a[0]) / length];
}

function wallRule({ house, levels, scene, add }: Context): void {
  for (const level of levels) {
    const openings = (level.layout.openings as readonly LayoutOpening[]).map((opening) => ({ opening, frame: frameOf(opening.line) }));
    const floor = level.storey.floorLevelM;
    const spaces = [
      ...level.rooms.filter((room) => !OPEN_AIR.includes(room.use)).map((room) => ({ flight: false, name: `room "${room.id}"`, german: `des Raums "${room.id}"`, id: room.id, ring: room.ring })),
      ...house.stairs.filter((stair) => (stair.from.storey === level.storey.id || stair.to.storey === level.storey.id) && stair.outline.length > 2).map((stair) => ({ flight: true, name: `stair "${stair.id}"`, german: `der Treppe "${stair.id}"`, id: stair.id, ring: stair.outline.map(point) })),
    ];
    const open = level.rooms.filter((room) => OPEN_AIR.includes(room.use));
    const indoors = ([x, y]: XY): boolean => {
      const column = scene.column(x, y).filter((span) => !isGround(span.solid));
      return !open.some((room) => contains([x, y], room.ring)) && column.some((span) => span.from >= floor + CEILING_FROM_M) && column.some((span) => span.to <= floor + FLOOR_TOLERANCE_M && span.to >= floor - VOID_M);
    };
    const overVoid = ([x, y]: XY): boolean => {
      const column = scene.column(x, y).filter((span) => !isGround(span.solid));
      return column.some((span) => span.from >= floor + CEILING_FROM_M) && column.some((span) => span.to <= floor - DROP_M && span.to >= floor - VOID_M);
    };
    const heights = [0.15, 0.5, 0.85, 1.2, 1.55, 1.9, 2.25, level.storey.heightM - 0.25].filter((height) => height <= level.storey.heightM - 0.25);
    for (const space of spaces) {
      space.ring.forEach(({ x, y }, edge) => {
        const a: XY = [x, y];
        const next = space.ring[(edge + 1) % space.ring.length]!;
        const b: XY = [next.x, next.y];
        const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
        if (length < 2 * WALL_STEP_M) return;
        const u: XY = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        const turned = outward(a, b);
        const n: XY = contains([a[0] + (u[0] * length) / 2 + turned[0] * 0.02, a[1] + (u[1] * length) / 2 + turned[1] * 0.02], space.ring) ? [-turned[0], -turned[1]] : turned;
        const misses: { readonly s: number; readonly heights: number[]; readonly panes: string[] }[] = [];
        for (let s = WALL_STEP_M / 2 + HAIR; s < length - 0.05; s += WALL_STEP_M) {
          const p: XY = [a[0] + u[0] * s, a[1] + u[1] * s];
          if (spaces.some((other) => other !== space && [0.02, 0.08, 0.2, 0.35, 0.5, OUTWARD_M].some((d) => contains([p[0] + n[0] * d, p[1] + n[1] * d], other.ring))) || overVoid([p[0] + n[0] * OUTWARD_M, p[1] + n[1] * OUTWARD_M])) continue;
          const panes: string[] = [];
          const missing = heights.filter((height) => {
            const held = openings.some(({ opening, frame }) => {
              const rel: XY = [p[0] - frame.a[0], p[1] - frame.a[1]];
              const station = rel[0] * frame.u[0] + rel[1] * frame.u[1];
              return Math.abs(frame.u[0] * n[0] + frame.u[1] * n[1]) < 0.2 && Math.abs(rel[0] * frame.n[0] + rel[1] * frame.n[1]) <= 0.65 && station > -0.12 && station < frame.length + 0.12 && (opening.headM <= (opening.sillM ?? 0) || (height > (opening.sillM ?? 0) - 0.1 && height < opening.headM + 0.1));
            });
            if (held) return false;
            const y = floor + height;
            const spans = scene.spans([p[0] - n[0] * INWARD_M, y, p[1] - n[1] * INWARD_M], [p[0] + n[0] * OUTWARD_M, y, p[1] + n[1] * OUTWARD_M], (solid) => !isGround(solid));
            if (runsOf(spans.filter((span) => !isGlazing(span.solid))).some((run) => run.to - run.from > WALL_MIN_M)) return false;
            const pane = spans.find((span) => isGlazing(span.solid))?.solid.id;
            if (pane !== undefined) panes.push(pane);
            return pane !== undefined || !space.flight || !indoors([p[0] + n[0] * OUTWARD_M, p[1] + n[1] * OUTWARD_M]);
          });
          if (missing.length > 0) misses.push({ s, heights: missing, panes });
        }
        let group: typeof misses = [];
        const flush = (): void => {
          if (group.length >= 2) {
            const point2 = (s: number): XY => [a[0] + u[0] * s, a[1] + u[1] * s];
            const from = point2(group[0]!.s - WALL_STEP_M / 2), to = point2(group[group.length - 1]!.s + WALL_STEP_M / 2);
            const seen = [...new Set(group.flatMap((item) => item.heights))].sort((x, y) => x - y);
            const width = group.length * WALL_STEP_M;
            const panes = [...new Set(group.flatMap((item) => item.panes))].slice(0, 3).map((id) => `"${id}"`).join(", ");
            add("house-model-wall", `${level.storey.id}/${space.id}/${edge}/${Math.round(group[0]!.s)}`,
              `The outer wall of ${space.name} (${level.storey.id}) has no solid wall from ${at(from)} to ${at(to)} (${en(width, 1)} m wide) at ${seen.map((h) => en(h)).join(", ")} m above the floor, and the layout has no opening there${panes === "" ? "" : ` although the body has the pane ${panes}`}.`,
              `Die Aussenwand ${space.german} (${level.storey.id}) hat von ${atDe(from)} bis ${atDe(to)} (${de(width, 1)} m breit) auf ${seen.map((h) => de(h)).join("; ")} m über dem Boden keine Wand, und der Grundriss hat dort keine Öffnung${panes === "" ? "" : `, obwohl der Körper dort die Scheibe ${panes} hat`}.`,
              { widthM: width });
          }
          group = [];
        };
        for (const miss of misses) {
          if (group.length > 0 && miss.s - group[group.length - 1]!.s > 1.5 * WALL_STEP_M) flush();
          group.push(miss);
        }
        flush();
      });
    }
  }
}

function grid(ring: Ring, step: number, inset: number): { readonly i: number; readonly j: number; readonly p: XY }[] {
  const box = bounds(ring);
  const out: { i: number; j: number; p: XY }[] = [];
  for (let i = 0, x = box.minX + inset + HAIR; x <= box.maxX - inset; i++, x += step)
    for (let j = 0, y = box.minY + inset + HAIR; y <= box.maxY - inset; j++, y += step) if (contains([x, y], ring) && boundaryDistance({ x, y }, ring) >= inset - 1e-6) out.push({ i, j, p: [x, y] });
  return out;
}

function patches<T extends { readonly i: number; readonly j: number }>(cells: readonly T[]): T[][] {
  const open = new Map(cells.map((cell) => [`${cell.i},${cell.j}`, cell] as const));
  const out: T[][] = [];
  for (const [key, cell] of open) {
    open.delete(key);
    const patch = [cell];
    for (let k = 0; k < patch.length; k++) {
      const { i, j } = patch[k]!;
      for (const [di, dj] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
        const next = open.get(`${i + di},${j + dj}`);
        if (next === undefined) continue;
        open.delete(`${i + di},${j + dj}`);
        patch.push(next);
      }
    }
    out.push(patch);
  }
  return out;
}

function surfaceRule({ house, levels, scene, add }: Context): void {
  for (const level of levels) {
    const holes = house.stairs.filter((stair) => stair.to.storey === level.storey.id).flatMap((stair) => [stair.well, stair.outline].map((ring) => (ring ?? []).map(point)));
    const floor = level.storey.floorLevelM;
    for (const room of level.rooms) {
      const cells = grid(room.ring, SURFACE_STEP_M, SURFACE_INSET_M).filter(({ p }) => !holes.some((ring) => ring.length > 2 && (contains(p, ring) || boundaryDistance({ x: p[0], y: p[1] }, ring) < 0.05)));
      const unfloored: ((typeof cells)[number] & { readonly below: number })[] = [];
      const uncovered: typeof cells = [];
      const under = OPEN_AIR.includes(room.use) ? THRESHOLD_STEP_M : FLOOR_TOLERANCE_M;
      const shaft = LIFT.test(room.id) && levels.some((other) => other.storey.floorLevelM < floor && other.rooms.some((item) => LIFT.test(item.id)));
      for (const cell of cells) {
        const [x, y] = cell.p;
        const bearing = shaft || ([[0, 0], [0.02, 0], [-0.02, 0], [0, 0.02], [0, -0.02]] as const).some(([dx, dy]) => scene.column(x + dx, y + dy).some((span) => span.from <= floor + FLOOR_TOLERANCE_M && span.to >= floor - under));
        if (!bearing) unfloored.push({ ...cell, below: Math.max(-Infinity, ...scene.column(x, y).filter((span) => span.to < floor).map((span) => span.to)) });
        if (!OPEN_AIR.includes(room.use) && !scene.column(x, y).some((span) => !isGround(span.solid) && span.from >= floor + CEILING_FROM_M)) uncovered.push(cell);
      }
      const report = (code: "house-model-floor" | "house-model-ceiling", failed: typeof cells, text: (area: number, p: XY, patch: typeof cells) => readonly [string, string]): void => {
        for (const patch of patches(failed)) {
          if (patch.length < 2) continue;
          const area = patch.length * SURFACE_STEP_M * SURFACE_STEP_M;
          const [english, german] = text(area, patch[0]!.p, patch);
          add(code, `${level.storey.id}/${room.id}/${patch[0]!.i},${patch[0]!.j}`, english, german, { areaM2: area });
        }
      };
      report("house-model-floor", unfloored, (area, p, patch) => {
        const below = Math.max(...(patch as typeof unfloored).map((cell) => cell.below));
        const gap = Number.isFinite(below) ? floor - below : undefined;
        return [
          `Room "${room.id}" (${level.storey.id}) has no floor at ${en(floor)} m over about ${en(area, 1)} m² from ${at(p)}${gap === undefined ? ": nothing lies below" : `: the next solid lies ${en(gap)} m lower`}.`,
          `Raum "${room.id}" (${level.storey.id}) hat auf ${de(floor)} m über rund ${de(area, 1)} m² ab ${atDe(p)} keinen Boden${gap === undefined ? ": darunter liegt nichts" : `: der nächste Körper liegt ${de(gap)} m tiefer`}.`,
        ];
      });
      report("house-model-ceiling", uncovered, (area, p) => [
        `Room "${room.id}" (${level.storey.id}) is open to the sky over about ${en(area, 1)} m² from ${at(p)}: no ceiling or roof above ${en(CEILING_FROM_M, 1)} m.`,
        `Raum "${room.id}" (${level.storey.id}) ist über rund ${de(area, 1)} m² ab ${atDe(p)} nach oben offen: über ${de(CEILING_FROM_M, 1)} m liegt weder Decke noch Dach.`,
      ]);
    }
  }
}

function stairRule({ house, levels, scene, add }: Context): void {
  for (const stair of house.stairs) {
    const lower = levels.find((level) => level.storey.id === stair.from.storey)?.storey.floorLevelM;
    const upper = levels.find((level) => level.storey.id === stair.to.storey)?.storey.floorLevelM;
    if (lower === undefined || upper === undefined || stair.outline.length < 3) continue;
    const ring = stair.outline.map(point);
    const columns = grid(ring, STAIR_STEP_M, 0).map(({ p }) => ({ p, runs: runsOf(scene.column(p[0], p[1])) }));
    const treadAt = (target: number) => columns.filter(({ runs }) => runs.some((run, index) => Math.abs(run.to - target) <= STAIR_TOLERANCE_M && (runs[index + 1]?.from ?? Infinity) > run.to + 0.3));
    const least = (0.3 * stair.goingM * stair.widthM) / STAIR_STEP_M ** 2;
    const rise = (upper - lower) / stair.risers;
    const treads = Array.from({ length: stair.risers - 1 }, (_, k) => ({ step: k + 1, height: lower + (k + 1) * rise, points: treadAt(lower + (k + 1) * rise) }));
    const missing = treads.filter((tread) => tread.points.length < least);
    const fail = (key: string, english: string, german: string, data?: Issue["data"]): void => add("house-model-stair", `${stair.id}/${key}`, `Stair "${stair.id}" ${english}.`, `Treppe "${stair.id}" ${german}.`, data);
    const where = `${at(stair.outline[0] as unknown as XY)}`;
    if (missing.length > 0) {
      const list = missing.slice(0, 5).map((tread) => `${tread.step} (${en(tread.height)} m)`).join(", ");
      fail("treads", `at ${where} lacks ${missing.length} of ${treads.length} treads with the rise ${en(rise, 3)} m, first ${list}`, `bei ${atDe(stair.outline[0] as unknown as XY)} fehlen ${missing.length} von ${treads.length} Tritten mit der Steigung ${de(rise, 3)} m, zuerst ${list.replaceAll(".", ",")}`, { missing: missing.length, riseM: rise });
      continue;
    }
    for (const [tread, floor, name, german] of [[treads[0]!, lower, "foot", "Antritt"], [treads[treads.length - 1]!, upper, "head", "Austritt"]] as const) {
      const reach = stair.goingM + 0.15;
      const lands = tread.points.some(({ p }, index) => index % 4 === 0 && Array.from({ length: 16 }, (_, k) => (k * Math.PI) / 8).some((angle) => [reach / 3, (2 * reach) / 3, reach].some((d) => scene.column(p[0] + d * Math.cos(angle), p[1] + d * Math.sin(angle)).some((span) => Math.abs(span.to - floor) <= STAIR_TOLERANCE_M + 0.002))));
      if (!lands) fail(name, `has at its ${name} no floor at ${en(floor)} m within ${en(reach)} m of the tread at ${at(tread.points[0]!.p)}`, `hat am ${german} keinen Boden auf ${de(floor)} m innert ${de(reach)} m vom Tritt bei ${atDe(tread.points[0]!.p)}`, { floorM: floor });
    }
    let worst: { step: number; clear: number; p: XY } | undefined;
    for (const tread of treads) {
      const inner = tread.points.filter(({ p }) => boundaryDistance({ x: p[0], y: p[1] }, ring) >= 0.15);
      const low = inner.flatMap(({ p, runs }) => {
        const next = runs.find((run) => run.from > tread.height + STAIR_TOLERANCE_M);
        return next !== undefined && next.from < tread.height + HEADROOM_M - 0.005 ? [{ p, clear: next.from - tread.height }] : [];
      });
      if (low.length <= inner.length / 2) continue;
      const lowest = low.reduce((a, b) => (b.clear < a.clear ? b : a));
      if (worst === undefined || lowest.clear < worst.clear) worst = { step: tread.step, clear: lowest.clear, p: lowest.p };
    }
    if (worst !== undefined) fail("headroom", `has only ${en(worst.clear)} m of headroom over tread ${worst.step} at ${at(worst.p)}; at least ${en(HEADROOM_M, 1)} m`, `hat über Tritt ${worst.step} bei ${atDe(worst.p)} nur ${de(worst.clear)} m Kopfhöhe; mindestens ${de(HEADROOM_M, 1)} m`, { clearM: worst.clear });
  }
}

type Net = { readonly solid: Body; readonly min: readonly number[]; readonly max: readonly number[] };

function netOf(solid: Body): Net {
  const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
  solid.positions.forEach((value, index) => {
    min[index % 3] = Math.min(min[index % 3]!, value);
    max[index % 3] = Math.max(max[index % 3]!, value);
  });
  return { solid, min, max };
}

/** 🥅️ Whether a strand of a net runs within {@link NET_REACH_M} of a place at a height: the mesh of a net is coarser than its real one, so its strands stand for the whole field between them. */
function netNear(nets: readonly Net[], [x, y]: XY, height: number): boolean {
  return nets.some(({ solid: { positions: q, indices }, min, max }) => {
    if (height < min[1] || height > max[1] || x < min[0] - NET_REACH_M || x > max[0] + NET_REACH_M || y < min[2] - NET_REACH_M || y > max[2] + NET_REACH_M) return false;
    for (let t = 0; t < indices.length; t += 3) {
      const corners = [indices[t]! * 3, indices[t + 1]! * 3, indices[t + 2]! * 3];
      const cut: XY[] = [];
      for (let k = 0; k < 3; k++) {
        const a = corners[k]!, b = corners[(k + 1) % 3]!;
        const from = q[a + 1]! - height, to = q[b + 1]! - height;
        if (from < 0 === to < 0) continue;
        const share = from / (from - to);
        cut.push([q[a]! + share * (q[b]! - q[a]!), q[a + 2]! + share * (q[b + 2]! - q[a + 2]!)]);
      }
      if (cut.length === 2 && boundaryDistance({ x, y }, cut.map(([u, v]) => ({ x: u, y: v }))) <= NET_REACH_M) return true;
    }
    return false;
  });
}

type Node = { readonly i: number; readonly j: number; readonly h: number; readonly ground: boolean };
type Edge = { readonly p: XY; readonly h: number; readonly drop: number; readonly low: boolean; readonly top: number };

function guardRule({ levels, body, scene, add }: Context): void {
  if (body.scale !== MODEL_SCALES[0]) return;
  const nets = body.solids.filter(isNet).map(netOf);
  const pipe = (solid: Body): boolean => body.pipes.some((id) => solid.id.startsWith(id));
  const boxes = levels.flatMap((level) => level.rooms.map((room) => bounds(room.ring)));
  if (boxes.length === 0) return;
  const site = [Math.min(...boxes.map((b) => b.minX)) - WALK_MARGIN_M, Math.min(...boxes.map((b) => b.minY)) - WALK_MARGIN_M, Math.max(...boxes.map((b) => b.maxX)) + WALK_MARGIN_M, Math.max(...boxes.map((b) => b.maxY)) + WALK_MARGIN_M] as [number, number, number, number];
  for (const { role, positions } of body.solids) {
    if (role !== "body") continue;
    for (let k = 0; k < positions.length; k += 3) {
      site[0] = Math.min(site[0], positions[k]! - SITE_MARGIN_M);
      site[1] = Math.min(site[1], positions[k + 2]! - SITE_MARGIN_M);
      site[2] = Math.max(site[2], positions[k]! + SITE_MARGIN_M);
      site[3] = Math.max(site[3], positions[k + 2]! + SITE_MARGIN_M);
    }
  }
  const [x0, y0] = site;
  const columns = Math.ceil((site[2] - x0) / WALK_CELL_M);
  const rows = Math.ceil((site[3] - y0) / WALK_CELL_M);
  const place = (i: number, j: number): XY => [x0 + i * WALK_CELL_M + HAIR, y0 + j * WALK_CELL_M + HAIR];
  const cache: (readonly { from: number; to: number; solids: readonly Body[] }[] | undefined)[] = new Array(columns * rows);
  const runs = (i: number, j: number) => (cache[j * columns + i] ??= runsOf(scene.column(...place(i, j))));
  const toppedBy = (i: number, j: number, h: number, keep: (solid: Body) => boolean): boolean => scene.column(...place(i, j)).some((span) => Math.abs(span.to - h) <= TOUCH_M && keep(span.solid));
  const walkable: (Node[] | undefined)[] = new Array(columns * rows);
  const surfaces = (i: number, j: number): Node[] =>
    (walkable[j * columns + i] ??= runs(i, j).flatMap((run, index, found) => ((found[index + 1]?.from ?? Infinity) >= run.to + BODY_M && !run.solids.every(pipe) ? [{ i, j, h: run.to, ground: toppedBy(i, j, run.to, isGround) }] : [])));
  const flats = new Map<string, boolean>();
  const flat = (i: number, j: number, h: number): boolean => {
    if (i < 0 || j < 0 || i >= columns || j >= rows) return false;
    const id = `${i},${j},${Math.round(h / TOUCH_M)}`;
    let found = flats.get(id);
    if (found === undefined) flats.set(id, (found = surfaces(i, j).some((node) => Math.abs(node.h - h) <= LEVEL_TOLERANCE_M && toppedBy(i, j, node.h, (solid) => solid.role === "body"))));
    return found;
  };
  const shifts = Array.from({ length: USABLE_CELLS }, (_, k) => k);
  const usable = ({ i, j, h }: Node): boolean => flat(i, j, h) && shifts.some((a) => shifts.some((b) => shifts.every((u) => shifts.every((v) => flat(i - a + u, j - b + v, h)))));
  const doors = levels.flatMap((level) => (level.layout.openings as readonly LayoutOpening[]).filter((opening) => opening.kind !== "window" && !opening.between.some((side) => LIFT.test(side))).map((opening) => {
    const frame = frameOf(opening.line);
    const floor = level.storey.floorLevelM;
    const leaves = new Set<Body>();
    for (const share of [0.15, 0.3, 0.5, 0.7, 0.85])
      for (const height of [0.02, 0.3, 0.7, 1.05]) {
        const p = along(frame, share * frame.length + HAIR, -0.35), q = along(frame, share * frame.length + HAIR, 0.35);
        for (const span of scene.spans([p[0], floor + height, p[1]], [q[0], floor + height, q[1]])) leaves.add(span.solid);
      }
    return { frame, floor, leaves };
  }));
  const blocks = (p: XY, q: XY, y: number): boolean => scene.spans([p[0], y, p[1]], [q[0], y, q[1]]).some(({ solid }) => !doors.some(({ frame, floor, leaves }) => {
    const rel: XY = [q[0] - frame.a[0], q[1] - frame.a[1]];
    const station = rel[0] * frame.u[0] + rel[1] * frame.u[1];
    return leaves.has(solid) && Math.abs(y - floor) < 1.4 && station > 0.05 && station < frame.length - 0.05 && Math.abs(rel[0] * frame.n[0] + rel[1] * frame.n[1]) <= 0.5;
  }));
  const meets = (p: XY, q: XY, y: number): boolean => scene.spans([p[0], y, p[1]], [q[0], y, q[1]]).length > 0;
  const key = (node: Node): string => `${node.i},${node.j},${Math.round(node.h * 50)}`;
  const seen = new Set<string>();
  const queue: Node[] = [];
  const visit = (node: Node): void => {
    const id = key(node);
    if (seen.has(id)) return;
    seen.add(id);
    queue.push(node);
  };
  const furnished = (p: XY, h: number): boolean => levels.some(({ storey, layout }) => h > storey.floorLevelM + LEVEL_TOLERANCE_M && h <= storey.floorLevelM + FURNITURE_M && layout.fixtures.some((fixture) => contains(p, fixture.outline.map(point))));
  const sideRays = (p: XY, q: XY, [di, dj]: XY) => [-0.06, -0.02, 0.02, 0.06].map((side) => [[p[0] + side * dj, p[1] + side * di], [q[0] + side * dj, q[1] + side * di]] as const);
  const guarded = (p: XY, q: XY, direction: XY, from: number, to: number): boolean => {
    const rays = sideRays(p, q, direction);
    const middle: XY = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2];
    for (let y = Math.max(from + GUARD_M - LEVEL_TOLERANCE_M, to + 0.005); y <= Math.max(from, to) + GUARD_M + 0.3; y += 0.03) if (rays.some(([a, b]) => meets(a, b, y)) || netNear(nets, middle, y)) return true;
    return false;
  };
  const climb = (node: Node, di: number, dj: number): void => {
    for (let k = 1; k <= CLIMB_REACH; k++) {
      const i = node.i + k * di, j = node.j + k * dj;
      if (i < 0 || j < 0 || i >= columns || j >= rows) return;
      for (const next of surfaces(i, j)) {
        const rise = Math.abs(next.h - node.h);
        if (rise <= WALK_STEP_M || rise > CLIMB_M + TOUCH_M || seen.has(key(next))) continue;
        if (usable(next) && !furnished(place(i, j), next.h) && !guarded(place(node.i, node.j), place(i, j), [di, dj], node.h, next.h)) visit(next);
      }
    }
  };
  for (let i = 0; i < columns; i++)
    for (let j = 0; j < rows; j++) for (const node of surfaces(i, j)) if (node.ground) visit(node);
  for (const level of levels)
    for (const room of level.rooms.filter((item) => !LIFT.test(item.id)))
      for (const { p } of grid(room.ring, 3 * WALK_CELL_M, 0.15)) {
        const i = Math.round((p[0] - x0) / WALK_CELL_M), j = Math.round((p[1] - y0) / WALK_CELL_M);
        for (const node of surfaces(i, j)) if (Math.abs(node.h - level.storey.floorLevelM) <= 0.05) visit(node);
      }
  const edges: Edge[] = [];
  for (let at_ = 0; at_ < queue.length; at_++) {
    const node = queue[at_]!;
    const p = place(node.i, node.j);
    for (const [di, dj] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
      const i = node.i + di, j = node.j + dj;
      if (i < 0 || j < 0 || i >= columns || j >= rows) continue;
      climb(node, di, dj);
      const steps = surfaces(i, j).filter((next) => Math.abs(next.h - node.h) <= WALK_STEP_M);
      for (const next of steps) {
        if (seen.has(key(next))) continue;
        const q = place(i, j);
        const base = Math.max(node.h, next.h);
        const left: XY = [q[0] + SHOULDER_M * dj, q[1] + SHOULDER_M * di], right: XY = [q[0] - SHOULDER_M * dj, q[1] - SHOULDER_M * di];
        if (!(node.ground && next.ground) && [0.3, 0.7, 1.05].some((height) => blocks(p, q, base + height) || blocks(left, right, base + height))) continue;
        visit(next);
      }
      if (steps.length > 0 || node.ground) continue;
      let beyond = 0;
      for (let k = 1; k <= 6 && beyond === 0; k++) {
        const u = node.i + k * di, v = node.j + k * dj;
        if (u < 0 || v < 0 || u >= columns - 1 || v >= rows - 1 || u < 1 || v < 1) break;
        if (surfaces(u, v).some((next) => Math.abs(next.h - node.h) <= WALK_STEP_M)) break;
        const open = (a: number, b: number): boolean => !runs(a, b).some((run) => run.to > node.h - DROP_M && run.from < node.h + GUARD_M);
        if (open(u, v) && open(u + di, v + dj)) beyond = k;
      }
      if (beyond === 0) continue;
      const far = place(node.i + (beyond + 1) * di, node.j + (beyond + 1) * dj);
      const rays = sideRays(p, far, [di, dj]);
      let top = 0;
      for (let height = GUARD_M + 0.3; height >= 0.4 && top === 0; height -= 0.03) if (rays.some(([a, b]) => meets(a, b, node.h + height)) || netNear(nets, [p[0] + (di * WALK_CELL_M) / 2, p[1] + (dj * WALK_CELL_M) / 2], node.h + height)) top = height;
      let nosing = node.h;
      for (const sense of [1, -1]) {
        let h = node.h;
        for (let k = 1; k <= 3; k++) {
          const u = node.i + sense * k * dj, v = node.j + sense * k * di;
          if (u < 0 || v < 0 || u >= columns || v >= rows) break;
          const next = surfaces(u, v).find((item) => Math.abs(item.h - h) <= WALK_STEP_M);
          if (next === undefined) break;
          h = next.h;
          nosing = Math.max(nosing, h);
        }
      }
      let low = false;
      for (let height = 0.005; height <= nosing - node.h + GUARD_GAP_M + 0.006 && !low; height += 0.02) low = rays.some(([a, b]) => meets(a, b, node.h + height));
      if (!low) low = meets(place(node.i + di, node.j + dj), far, node.h - 0.03);
      if (top >= GUARD_M - 0.02 && low) continue;
      const below = Math.max(-Infinity, ...runs(node.i + beyond * di, node.j + beyond * dj).filter((run) => run.to < node.h).map((run) => run.to));
      edges.push({ p: [p[0] + (di * WALK_CELL_M) / 2, p[1] + (dj * WALK_CELL_M) / 2], h: node.h, drop: node.h - below, low, top });
    }
  }
  const open = new Set(edges);
  for (const first of open) {
    open.delete(first);
    const run = [first];
    for (let k = 0; k < run.length; k++)
      for (const other of open)
        if (Math.hypot(other.p[0] - run[k]!.p[0], other.p[1] - run[k]!.p[1]) <= 0.25 && Math.abs(other.h - run[k]!.h) <= 0.4) {
          open.delete(other);
          run.push(other);
        }
    if (run.length < 3) continue;
    const xs = run.map((edge) => edge.p[0]), ys = run.map((edge) => edge.p[1]);
    const from: XY = [Math.min(...xs), Math.min(...ys)], to: XY = [Math.max(...xs), Math.max(...ys)];
    const level = Math.min(...run.map((edge) => edge.h));
    const drop = Math.max(...run.map((edge) => edge.drop));
    const best = Math.min(...run.map((edge) => edge.top));
    const low = run.every((edge) => edge.low);
    const length = run.length * WALK_CELL_M;
    const fault = best >= GUARD_M - 0.02 ? [`the guard leaves a gap of more than ${en(GUARD_GAP_M)} m at the floor`, `die Sicherung lässt am Boden mehr als ${de(GUARD_GAP_M)} m offen`] : best === 0 ? ["there is no guard", "es gibt keine Absturzsicherung"] : [`the guard is only ${en(best)} m high`, `die Sicherung ist nur ${de(best)} m hoch`];
    add("house-model-guard", `${Math.round(level)}/${Math.round(from[0])},${Math.round(from[1])}/${Math.round(to[0])},${Math.round(to[1])}`,
      `A person reaches an edge at height ${en(level)} m between ${at(from)} and ${at(to)} (about ${en(length, 1)} m long) with a drop of ${Number.isFinite(drop) ? en(drop) : "more than 10"} m: ${fault[0]}.`,
      `Eine Person erreicht auf Höhe ${de(level)} m zwischen ${atDe(from)} und ${atDe(to)} eine Kante (rund ${de(length, 1)} m lang) mit ${Number.isFinite(drop) ? de(drop) : "mehr als 10"} m Absturzhöhe: ${fault[1]}.`,
      { levelM: level, lengthM: length, guardM: best, guardedBelow: low ? 1 : 0 });
  }
}

const AROUND: readonly Vec[] = [-1, 0, 1].flatMap((x) => [-1, 0, 1].flatMap((y) => [-1, 0, 1].flatMap((z) => (x === 0 && y === 0 && z === 0 ? [] : [[x, y, z] as const]))));

function supportRule({ body, scene, add }: Context): void {
  const carrying = body.solids.filter((solid) => solid.role !== "texture");
  const parts = partsOf(carrying);
  const groups = touchingGroups(parts, TOUCH_M);
  const members = Array.from({ length: groups.count }, () => [] as number[]);
  parts.forEach((_, index) => members[groups.group[index]!]!.push(index));
  members.forEach((list, group) => {
    const solids = list.map((index) => carrying[parts[index]!.solid]!);
    if (solids.some(isGround) || list.some((index) => parts[index]!.min[1] <= TOUCH_M)) return;
    const own = solids.filter((solid) => solid.role === "body" || solid.role === "detail");
    if (own.length === 0) return;
    const { gapM, nearest } = groupGap(parts, groups, group, 1);
    const part = parts[list[0]!]!;
    const where: XY = [(part.min[0] + part.max[0]) / 2, (part.min[2] + part.max[2]) / 2];
    const near = parts[nearest]?.id;
    add("house-model-support", `float/${own[0]!.id}`,
      `Solid "${own[0]!.id}"${list.length > 1 ? ` and ${list.length - 1} more` : ""} at ${at(where)}, height ${en(part.min[1])} m, floats: ${gapM < 1 ? `${en(gapM * 1000, 0)} mm from "${near}"` : "more than 1 m from everything"}.`,
      `Körper "${own[0]!.id}"${list.length > 1 ? ` und ${list.length - 1} weitere` : ""} bei ${atDe(where)}, Höhe ${de(part.min[1])} m, schwebt: ${gapM < 1 ? `${de(gapM * 1000, 0)} mm von "${near}"` : "mehr als 1 m von allem"}.`,
      { gapM });
  });
  for (const end of body.pipeEnds) {
    const reach = end.radiusM + TOUCH_M + 0.003;
    const other = (solid: Body): boolean => solid.id !== end.solid;
    if (AROUND.some((d) => {
      const length = Math.hypot(...d);
      return scene.spans(end.at, [end.at[0] + (d[0] / length) * reach, end.at[1] + (d[1] / length) * reach, end.at[2] + (d[2] / length) * reach], other).length > 0;
    })) continue;
    const where: XY = [end.at[0], end.at[2]];
    add("house-model-support", `pipe/${end.solid}/${Math.round(end.at[0])},${Math.round(end.at[1])},${Math.round(end.at[2])}`,
      `The pipe "${end.solid}" ends free at ${at(where)}, height ${en(end.at[1])} m: nothing lies within ${en(reach * 1000, 0)} mm.`,
      `Das Rohr "${end.solid}" endet frei bei ${atDe(where)}, Höhe ${de(end.at[1])} m: innert ${de(reach * 1000, 0)} mm liegt nichts.`);
  }
}

function drawingRule({ levels, body, add }: Context): void {
  for (const plan of body.plans) {
    const level = levels.find((item) => item.storey.id === plan.storey);
    if (level === undefined) continue;
    const openings = (level.layout.openings as readonly LayoutOpening[]).map((opening) => ({ opening, frame: frameOf(opening.line) }));
    const near = (frame: Frame, ring: Ring): boolean => ring.some((_, index) => {
      const a = ring[index]!, b = ring[(index + 1) % ring.length]!;
      return [0, 0.25, 0.5, 0.75].some((t) => {
        const rel: XY = [a.x + (b.x - a.x) * t - frame.a[0], a.y + (b.y - a.y) * t - frame.a[1]];
        const station = rel[0] * frame.u[0] + rel[1] * frame.u[1];
        return station > -0.05 && station < frame.length + 0.05 && Math.abs(rel[0] * frame.n[0] + rel[1] * frame.n[1]) <= 0.6;
      });
    }) || contains(along(frame, frame.length / 2, 0), ring);
    const fail = (key: string, english: string, german: string): void => add("house-model-drawing", `${plan.id}/${key}`, `Floor plan "${plan.id}" ${english}.`, `Grundriss "${plan.id}" ${german}.`);
    for (const { opening, frame } of openings) {
      const middle = along(frame, frame.length / 2, 0);
      if ((opening.sillM ?? 0) >= plan.cutM - 0.05 || opening.headM <= plan.cutM + 0.05) continue;
      const struck = [0.25, 0.5, 0.75].filter((share) => [-0.01, 0.01].some((w) => plan.walls.some((ring) => contains(along(frame, share * frame.length, w), ring))));
      if (struck.length >= 2) fail(`wall/${opening.id}`, `draws a cut wall across the opening "${opening.id}" at ${at(middle)}`, `zeichnet eine geschnittene Wand über die Öffnung "${opening.id}" bei ${atDe(middle)}`);
      if (opening.kind === "window" && plan.panes.length > 0 && !plan.panes.some((pane) => near(frame, pane.ring))) fail(`pane/${opening.id}`, `draws no pane in the window "${opening.id}" at ${at(middle)}`, `zeichnet im Fenster "${opening.id}" bei ${atDe(middle)} keine Scheibe`);
    }
    for (const pane of plan.panes.filter((item) => item.cut)) {
      if (openings.some(({ frame }) => near(frame, pane.ring))) continue;
      const centre: XY = [pane.ring.reduce((sum, p) => sum + p.x, 0) / pane.ring.length, pane.ring.reduce((sum, p) => sum + p.y, 0) / pane.ring.length];
      if (!level.rooms.some((room) => !OPEN_AIR.includes(room.use) && boundaryDistance({ x: centre[0], y: centre[1] }, room.ring) <= 0.5)) continue;
      fail(`extra/${pane.id}`, `draws the cut pane "${pane.id}" at ${at(centre)} where the layout has no opening`, `zeichnet die geschnittene Scheibe "${pane.id}" bei ${atDe(centre)}, wo der Grundriss keine Öffnung hat`);
    }
  }
}

const RULES: Readonly<Record<(typeof MODEL_CODES)[number], (context: Context) => void>> = {
  "house-model-opening": openingRule,
  "house-model-wall": wallRule,
  "house-model-floor": surfaceRule,
  "house-model-ceiling": () => {},
  "house-model-stair": stairRule,
  "house-model-guard": guardRule,
  "house-model-support": supportRule,
  "house-model-drawing": drawingRule,
};

/** ⚖️ Every finding of the model rules for the bodies of a house; equal findings of several scales are told once with all their scales. */
export function judgeModel(house: ModelHouse, bodies: readonly ModelBody[], codes: readonly (typeof MODEL_CODES)[number][] = MODEL_CODES): readonly Issue[] {
  const levels: Level[] = house.storeys.flatMap((storey) => (storey.layout === undefined ? [] : [{ storey, layout: storey.layout, rooms: storey.layout.rooms.filter((room) => room.outline.length > 2).map((room) => ({ ...room, ring: room.outline.map(point) })) }]));
  if (levels.length === 0) return [];
  const found = new Map<string, Finding & { readonly scales: number[] }>();
  for (const body of bodies) {
    const scene = sceneOf(body.solids);
    const add: Add = (code, key, english, german, data) => {
      if (!codes.includes(code)) return;
      const id = `${code}/${key}`;
      const known = found.get(id);
      if (known === undefined) found.set(id, { code, key, scale: body.scale, scales: [body.scale], en: english, de: german, ...(data === undefined ? {} : { data }) });
      else if (!known.scales.includes(body.scale)) known.scales.push(body.scale);
    };
    const context: Context = { house, levels, body, scene, add };
    for (const rule of new Set(codes.map((code) => (code === "house-model-ceiling" ? surfaceRule : RULES[code])))) rule(context);
  }
  return MODEL_CODES.flatMap((code) => [...found.values()].filter((finding) => finding.code === code)).map(({ code, scale, scales, en: english, de: german, data }) => {
    const names = scales.map((value) => `1:${value}`).join(", ");
    return { path: `volumes.${scale}.body`, code, message: { en: `${names}: ${english}`, de: `${names}: ${german}` }, ...(data === undefined ? {} : { data }) };
  });
}

function pipeEndsOf(asset: Asset, scale: number, bones: ReturnType<typeof evaluate>["bones"]): PipeEnd[] {
  const pipes = (asset.building?.pipes ?? []).map((pipe) => pipe.id as string);
  const volume = asset.volumes?.[String(scale) as "50"];
  if (volume === undefined || volume.status !== "authored") return [];
  const posed = posedFrames(asset, bones as never);
  return (volume.body as readonly VolumeSolid[]).flatMap((solid) => {
    if (solid.kind !== "loft" || solid.repeat !== undefined || !pipes.some((id) => solid.id.startsWith(id))) return [];
    const sections = solid.sections;
    const [first, last] = [sections[0]!, sections[sections.length - 1]!];
    if (Math.hypot(first.at[0] - last.at[0], first.at[1] - last.at[1], first.at[2] - last.at[2]) < 0.01) return [];
    const frame = posed(solid);
    const transform = solid.transform;
    return [first, last].map((section) => {
      let p: readonly [number, number, number] = [section.at[0] * (transform?.scale?.[0] ?? 1), section.at[1] * (transform?.scale?.[1] ?? 1), section.at[2] * (transform?.scale?.[2] ?? 1)];
      if (transform?.rotation !== undefined) {
        const [qx, qy, qz, qw] = transform.rotation;
        const t: Vec = [2 * (qy * p[2] - qz * p[1]), 2 * (qz * p[0] - qx * p[2]), 2 * (qx * p[1] - qy * p[0])];
        p = [p[0] + qw * t[0] + qy * t[2] - qz * t[1], p[1] + qw * t[1] + qz * t[0] - qx * t[2], p[2] + qw * t[2] + qx * t[1] - qy * t[0]];
      }
      const [a, b, c] = [p[0] + (transform?.translation?.[0] ?? 0), p[1] + (transform?.translation?.[1] ?? 0), p[2] + (transform?.translation?.[2] ?? 0)];
      return { solid: solid.id, radiusM: Math.max(section.rx, section.ry), at: [frame.o.x + a * frame.u.x + b * frame.v.x + c * frame.w.x, frame.o.y + a * frame.u.y + b * frame.v.y + c * frame.w.y, frame.o.z + a * frame.u.z + b * frame.v.z + c * frame.w.z] as const };
    });
  });
}

function plansOf(asset: Asset, scale: number): Plan[] {
  const representation = asset.representations?.[String(scale) as "50"];
  if (representation?.status !== "authored") return [];
  return (representation.drawings ?? []).flatMap((drawing) => {
    if (drawing.kind !== "floor-plan" || drawing.storey === undefined) return [];
    const shapes = drawing.geometry.flatMap((shape): { readonly shape: Shape; readonly ring: Ring }[] => {
      if (shape.kind === "rect") return [{ shape, ring: [[shape.x, shape.y], [shape.x + shape.w, shape.y], [shape.x + shape.w, shape.y + shape.h], [shape.x, shape.y + shape.h]].map(([x, y]) => ({ x: x!, y: y! })) }];
      if (shape.kind === "poly" && shape.closed === true) return [{ shape, ring: shape.points.map(point) }];
      return [];
    });
    return [{
      id: drawing.id,
      storey: drawing.storey,
      cutM: (drawing.section?.plane ?? Number.NaN) - (asset.building?.storeys.find((storey) => storey.id === drawing.storey)?.floorLevelM ?? 0) || 1,
      walls: shapes.filter(({ shape }) => shape.cut === true && shape.filled === true && shape.hatch !== undefined).map(({ ring }) => ring),
      panes: shapes.filter(({ shape }) => /glass|glazing/.test(shape.material ?? "") && !/rail|safety/.test(shape.material ?? "")).map(({ shape, ring }) => ({ id: shape.id, ring, cut: shape.cut === true })),
    }];
  });
}

/** 🧊️ The bodies of the scales of {@link MODEL_SCALES} of a house in its default pose. */
export function modelBodies(asset: Asset): ModelBody[] {
  return MODEL_SCALES.flatMap((scale) => {
    const volume = asset.volumes?.[String(scale) as "50"];
    if (volume === undefined || volume.status !== "authored") return [];
    const representation = asset.representations?.[String(scale) as "50"];
    const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, representation?.status === "authored" ? { kind: "scale", scale: { denominator: scale as ScaleDenominator } } : undefined);
    const roles = new Map((volume.body as readonly VolumeSolid[]).map((solid) => [solid.id, solid] as const));
    const solids = worldSolids(asset, state.bones as never, scale, "body").map((world) => ({ ...world, role: roles.get(world.id)!.role }));
    return [{ scale, solids, pipes: (asset.building?.pipes ?? []).map((pipe) => pipe.id as string), pipeEnds: pipeEndsOf(asset, scale, state.bones), plans: plansOf(asset, scale) }];
  });
}

/** 🏠️ Every model finding of a house whose storeys carry a layout. */
export function modelIssues(asset: Asset): readonly Issue[] {
  const building = asset.building;
  if (asset.category !== "houses" || building === undefined || !building.storeys.some((storey) => storey.layout !== undefined)) return [];
  return judgeModel({ storeys: building.storeys, stairs: building.stairs ?? [] }, modelBodies(asset), LIVE_CODES);
}
