/** 🧭️ Proposes the loft ops of one person for the hand: suggest.ts <id> [--in file] [--ops file] [--scales 50,100] [--share 0.75] [--write] starts from the ops of `ops/<id>.json` (if any), and per scale, while a view of the default pose lies farther than `share` of the guard's limit from its body, tries at the worst place every body solid next to it that a loft can state (loft, capsule, ellipsoid; alone, then the first six in pairs, then all together) as the op `loft` of `refit.ts`, every other solid as the op `trace` of that view (in place of the filled shape of its id, as a new shape `<id>-body` beside a stroke of its id, or in place of that stroke) and the removal of a filled shape that no solid is named after (kept only where the view then lies nearer to its body) and keeps the one that lowers the excess of the three views most (then the number of cells beyond the share). An op that adds a finding of `validateAsset` is not kept. It stops where no solid helps and names that place: it is then left to the hand. A new shape is painted like the filled shape of its bone lowest in the depth order of the view (else the lowest filled shape of the view) and lies just under it. With `--write` the ops (the kept notes last) replace `ops/<id>.json`.
 * @see ./refit.ts — the ops */
import { parseArgs } from "node:util";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { project } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { clusters, edgeDistance, inside, offences, scene, tileMasks, tiles, type Offence } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️silhouette/R4-P/lib.ts";
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { VIEWS, applyOp, sectionsOf } from "./ops.ts";

const { validateAsset } = await import("../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/📦️packages/🟦️typescript/🟦️.ts");
const { values, positionals } = parseArgs({ allowPositionals: true, options: { in: { type: "string" }, scales: { type: "string" }, share: { type: "string" }, write: { type: "boolean" }, rounds: { type: "string" }, ops: { type: "string" } } });
const name = positionals[0]!;
const file = values.ops ?? join(import.meta.dir, "ops", `${name}.json`);
const given = existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")) as any[]) : [];
const share = Number(values.share ?? 0.75);
let asset = readDoc(values.in ?? name).doc.asset;
const kept: any[] = given.filter((o) => o.op !== "note");
const notes = given.filter((o) => o.op === "note");
for (const o of kept) applyOp(asset, o);

type Seen = { excess: number; cells: number; worst: { view: string; d: number; top: Offence; solids: string[]; shapes: { id: string; bone: string; filled: boolean; in: boolean; d: number; inside: string[] }[]; insideOf: (id: string) => string[]; alike: (id: string, solids: readonly string[]) => boolean } | undefined; line: string };
const look = (a: any, scale: number): Seen => {
  let [excess, cells] = [0, 0];
  let worst: Seen["worst"];
  const parts: string[] = [];
  for (const view of VIEWS) {
    const sc = scene(a, scale, view);
    const limit = 2 * sc.feature * share;
    const all: Offence[] = [];
    let d = 0;
    for (const t of tiles(sc)) {
      const { m, drawn, vol, width, height } = tileMasks(sc, t);
      d = Math.max(d, m.hausdorffM);
      if (m.hausdorffM > limit + 1e-9) all.push(...offences(sc, t, drawn, vol, width, height, limit + 1e-9));
    }
    parts.push(`${view} ${(d * 1000).toFixed(1)}`);
    if (all.length === 0) continue;
    excess += d - limit;
    cells += all.length;
    if (worst === undefined || d > worst.d) {
      const top = clusters(all, 6 * sc.feature)[0]![0]!;
      const near = (sc.solids as any[]).map((w) => {
        let best = Infinity;
        for (let i = 0; i < w.positions.length; i += 3) { const p = project(view as never, w.positions[i], w.positions[i + 1], w.positions[i + 2]); best = Math.min(best, Math.hypot(p.x - top.x, p.y - top.y)); }
        return { id: w.id as string, d: best };
      }).filter((s) => s.d < 8 * sc.feature).sort((p, q) => p.d - q.d).slice(0, 8).map((s) => s.id);
      const centres = (sc.solids as any[]).map((w) => {
        let [x, y] = [0, 0];
        for (let i = 0; i < w.positions.length; i += 3) { const p = project(view as never, w.positions[i], w.positions[i + 1], w.positions[i + 2]); x += p.x; y += p.y; }
        return { id: w.id as string, at: { x: (3 * x) / w.positions.length, y: (3 * y) / w.positions.length }, box: boxOf(Array.from({ length: w.positions.length / 3 }, (_, i) => project(view as never, w.positions[3 * i], w.positions[3 * i + 1], w.positions[3 * i + 2]))) };
      });
      const shapes = sc.evaluated.map((e: any) => ({ id: e.shape.id as string, bone: e.shape.bone as string, filled: e.closed && e.shape.filled !== false, in: e.closed && inside(top, e.rings), d: edgeDistance(top, e.rings, e.closed), rings: e.rings })).filter((e) => e.in || e.d < 4 * sc.feature).sort((p, q) => p.d - q.d).slice(0, 6).map(({ rings, ...e }) => ({ ...e, inside: e.filled ? centres.filter((c) => inside(c.at, rings)).map((c) => c.id) : [] }));
      const alike = (id: string, solids: readonly string[]): boolean => {
        const e = sc.evaluated.find((q: any) => q.shape.id === id && q.closed && q.shape.filled !== false);
        const boxes = centres.filter((c) => solids.includes(c.id)).map((c) => c.box);
        if (e === undefined || boxes.length === 0) return false;
        const [a, b] = [boxOf(e.rings.flat()), boxes.reduce((p, q) => [Math.min(p[0], q[0]), Math.max(p[1], q[1]), Math.min(p[2], q[2]), Math.max(p[3], q[3])])];
        const near = (m: number, n: number): boolean => Math.abs(m - n) <= Math.max(3 * sc.feature, 0.3 * Math.max(m, n));
        return near(a[1] - a[0], b[1] - b[0]) && near(a[3] - a[2], b[3] - b[2]) && Math.abs(a[0] - b[0]) <= 4 * sc.feature && Math.abs(a[2] - b[2]) <= 4 * sc.feature;
      };
      worst = { view, d, top, solids: near, shapes, alike, insideOf: (id) => { const e = sc.evaluated.find((q: any) => q.shape.id === id && q.closed && q.shape.filled !== false); return e === undefined ? [] : centres.filter((c) => inside(c.at, e.rings)).map((c) => c.id); } };
    }
  }
  return { excess, cells, worst, line: parts.join(" ") };
};
const boxOf = (points: readonly { x: number; y: number }[]): [number, number, number, number] => [Math.min(...points.map((p) => p.x)), Math.max(...points.map((p) => p.x)), Math.min(...points.map((p) => p.y)), Math.max(...points.map((p) => p.y))];
const better = (a: Seen, b: Seen): boolean => a.excess < b.excess - 1e-6 || (Math.abs(a.excess - b.excess) <= 1e-6 && a.cells < b.cells);

/** 🎨️ The op that draws a solid as the shape `id`: a loft in the three views where a loft states it, else its traced outline in the one view; where a view does not draw `id` yet, the new shape lies just under the shape `paint` (a solid that a redrawn shape used to cover lies under that shape), else under the lowest filled shape of its bone (else of the view), and is painted like it; a shape of the material of the solid comes first in each of these. */
const opFor = (a: any, scale: string, solid: any, view: string, id: string, paint?: string): any | undefined => {
  if (solid === undefined || solid.texture === true || solid.slender === true || solid.repeat !== undefined) return undefined;
  const lofted = loftable(solid);
  const views = lofted ? VIEWS : [view];
  const geometry = a.representations[scale].geometry;
  const drawn = views.map((v) => (geometry[v] as any[]).find((s) => s.id === id));
  if (lofted && drawn.every((s) => s?.kind === "loft" && s.bone === solid.bone && JSON.stringify(s.sections[0]) === JSON.stringify(solid.sections?.[0] ?? s.sections[0]))) return undefined;
  if (kept.some((k) => k.scale === scale && (k.id ?? k.solid ?? k.solids?.[0]) === id && (k.op === "loft" || (k.op === "trace" && k.view === view)))) return undefined;
  const op: any = lofted ? { op: "loft", scale, solid: solid.id } : { op: "trace", scale, view, solids: [solid.id] };
  if (id !== solid.id) op.id = id;
  const z: Record<string, number> = {};
  let like: string | undefined;
  for (const v of views) {
    const list = geometry[v] as any[];
    if (list.some((s) => s.id === id)) continue;
    const filled = list.filter((s) => s.filled !== false && s.role === "body" && s.z !== undefined);
    const pool = filled.filter((s) => s.bone === solid.bone);
    const lowest = (some: any[]): any => (some.length === 0 ? undefined : some.reduce((p, q) => (q.z < p.z ? q : p)));
    const same = (some: any[]): any[] => some.filter((s) => s.material !== undefined && s.material === solid.material);
    const under = same(list.filter((s) => s.id === paint))[0] ?? lowest(same(pool)) ?? lowest(same(filled)) ?? list.find((s) => s.id === paint) ?? lowest(pool) ?? lowest(filled);
    like ??= under.id;
    z[v] = Math.round((under.z - 0.0005) * 1e6) / 1e6;
  }
  if (like !== undefined && drawn.every((s) => s === undefined)) op.like = like;
  if (Object.keys(z).length > 0) op.z = lofted ? z : z[view];
  return op;
};

/** 🗳️ Every op worth a try at the worst place: each solid next to it as the shape of its own id, together with the solids of its bone the shape lay over that no view draws under their own id (as `<id>-body` beside a stroke or a shape of another bone that has its id, or in place of that), each filled shape next to it that no solid is named after as a solid of its bone or as the traced union of the solids of its bone and the bones below it that it lies over and the view does not draw under their own id, and the removal of such a shape when it is a helper (`core`, `fill`). A shape takes the place of solids only where their box in the view is its own (width and height within 30 % or three smallest features, the corner within four). */
const candidatesAt = (a: any, scale: string, worst: NonNullable<Seen["worst"]>): any[][] => {
  const body = a.volumes[scale].body as any[];
  const ids = new Set(body.map((b) => b.id));
  const geometry = a.representations[scale].geometry;
  const out: any[][] = [];
  const free = (sid: string): boolean => { const b = body.find((q) => q.id === sid); return b !== undefined && b.texture !== true && b.slender !== true && b.repeat === undefined && ["body", "detail"].includes(b.role) && VIEWS.every((v) => !(geometry[v] as any[]).some((q) => q.id === sid)); };
  for (const sid of worst.solids) {
    const solid = body.find((b) => b.id === sid);
    const own = VIEWS.map((v) => (geometry[v] as any[]).find((s) => s.id === sid));
    const usable = own.every((s) => s === undefined || (s.bone === solid.bone && s.filled !== false && ["body", "detail", "glazing"].includes(s.role)));
    const main = opFor(a, scale, solid, worst.view, usable ? sid : `${sid}-body`);
    const beside = usable && main !== undefined ? worst.insideOf(sid).filter((c) => c !== sid && free(c) && body.find((b) => b.id === c).bone === solid.bone) : [];
    if (main?.op === "trace") out.push([{ ...main, solids: [sid, ...beside] }]);
    else out.push([main, ...beside.map((c) => opFor(a, scale, body.find((b) => b.id === c), worst.view, c, sid))]);
    if (!usable) out.push([opFor(a, scale, solid, worst.view, sid)]);
  }
  for (const e of worst.shapes) {
    if (!e.filled || ids.has(e.id) || ids.has(e.id.replace(/-body$/u, ""))) continue;
    for (const solid of body.filter((b) => b.bone === e.bone && b.role === "body" && VIEWS.every((v) => !(geometry[v] as any[]).some((s) => s.id === b.id)) && worst.alike(e.id, [b.id]))) out.push([opFor(a, scale, solid, worst.view, e.id)]);
    const under = e.inside.filter((sid) => { const b = body.find((q) => q.id === sid); return b !== undefined && b.texture !== true && b.slender !== true && b.role === "body" && within(a, b.bone, e.bone) && !(geometry[worst.view] as any[]).some((q) => q.id === sid); });
    if (under.length > 0 && worst.alike(e.id, under) && !kept.some((k) => k.op === "trace" && k.scale === scale && k.view === worst.view && k.id === e.id)) out.push([{ op: "trace", scale, view: worst.view, id: e.id, bone: e.bone, solids: under }]);
    if (/(^|-)(core|fill)(-|$)/u.test(e.id)) out.push([{ op: "remove", scale, view: worst.view, id: e.id }]);
  }
  const seen = new Set<string>();
  return out.map((bundle) => bundle.filter((o) => o !== undefined)).filter((bundle) => bundle.length > 0 && !seen.has(JSON.stringify(bundle)) && seen.add(JSON.stringify(bundle)));
};

const nameOf = (bundle: any[]): string => `${bundle[0].op === "remove" ? "-" : ""}${bundle[0].id ?? bundle[0].solid ?? bundle[0].solids[0]}`;
const loftable = (solid: any): boolean => { try { sectionsOf(solid); return true; } catch { return false; } };
const boneOf = (a: any, id: string): any => (a.rig.bones as any[]).find((b) => b.id === id);
const within = (a: any, bone: string, root: string): boolean => { for (let b = boneOf(a, bone); b !== undefined; b = boneOf(a, b.parent)) if (b.id === root) return true; return false; };
const trial = (ops: any[]): any | undefined => {
  const copy = structuredClone(asset);
  try { for (const o of ops) applyOp(copy, o); } catch { return undefined; }
  return copy;
};
const scales = (values.scales ?? "50,100,200,500").split(",").filter((s) => asset.representations[s]?.status === "authored" && asset.volumes?.[s]?.status === "authored");
const issues = (validateAsset(asset) as unknown[]).length;
for (const scale of scales) {
  let now = look(asset, Number(scale));
  console.log(`1:${scale} start: ${now.line} (excess ${(now.excess * 1000).toFixed(1)} mm, ${now.cells} cells)`);
  for (let round = 0; round < Number(values.rounds ?? 40) && now.worst !== undefined; round++) {
    const candidates = candidatesAt(asset, scale, now.worst);
    let best: { ops: any[]; seen: Seen; next: any } | undefined;
    const attempt = (ops: any[]): void => {
      const next = trial(ops);
      if (next === undefined) return;
      const seen = look(next, Number(scale));
      if (better(seen, best?.seen ?? now) && (validateAsset(next) as unknown[]).length <= issues) best = { ops, seen, next };
    };
    for (const bundle of candidates) attempt(bundle);
    if (best === undefined) for (let i = 0; i < Math.min(6, candidates.length); i++) for (let j = i + 1; j < Math.min(6, candidates.length); j++) if (nameOf(candidates[i]) !== nameOf(candidates[j])) attempt([...candidates[i]!, ...candidates[j]!]);
    if (best === undefined && candidates.length > 2) attempt(candidates.filter((o, k) => o[0].op !== "remove" && candidates.findIndex((q) => nameOf(q) === nameOf(o)) === k).flat());
    if (best === undefined) {
      console.log(`1:${scale} LEFT TO THE HAND: ${now.worst.view} ${(now.worst.d * 1000).toFixed(1)} mm at (${now.worst.top.x.toFixed(3)}, ${now.worst.top.y.toFixed(3)}) on the ${now.worst.top.side} boundary; solids ${now.worst.solids.join(", ")}; shapes ${now.worst.shapes.map((e) => `${e.id}@${e.bone}${e.filled ? "" : " (stroke)"}${e.in ? " in" : ""} ${(e.d * 1000).toFixed(0)}`).join(", ")}; tried ${candidates.map(nameOf).join(", ") || "none"}`);
      break;
    }
    asset = best.next;
    kept.push(...best.ops);
    now = best.seen;
    console.log(`1:${scale} + ${best.ops.map((o) => `${o.op === "remove" ? `remove ${o.view} ` : ""}${o.id ?? o.solid ?? o.solids[0]}${o.op === "trace" ? ` traced in the ${o.view}` : ""}${o.like ? ` (new, like ${o.like})` : ""}`).join(" + ")}: ${now.line} (excess ${(now.excess * 1000).toFixed(1)} mm, ${now.cells} cells)`);
  }
  if (now.worst === undefined) console.log(`1:${scale} done: ${now.line}`);
}
if (values.write) {
  writeFileSync(file, `[\n${[...kept, ...notes].map((o) => `  ${JSON.stringify(o)}`).join(",\n")}\n]\n`);
  console.log(`${kept.length} ops written to ${file}`);
}
