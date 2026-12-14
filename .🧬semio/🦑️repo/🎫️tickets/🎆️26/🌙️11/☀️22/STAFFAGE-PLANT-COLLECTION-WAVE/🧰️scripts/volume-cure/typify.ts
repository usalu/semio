/** 🌳 Typifies the crown of a coarse scale from the next finer one, the way a cartographer generalises: the foliage masses of the finer scale are kept where they are, neighbours on the same limb whose common convex envelope stays within the tolerance of the scale are merged into that envelope, and every mass is faceted anew with fewer corner points (its outline corners in the three views first). The drawing of the scale shows these masses as `body` shapes (one per limb and material), so drawing and body are one definition; where the finer scale is typified too, every outline takes its place in the depth order of the view and its tone from the outline of the same limb and material there, so the coarser drawings are painted like the finer one (a scale that drew its whole crown as one outline would else paint every mass at one depth and in one tone, the shade core over the sun masses in front of it); leaf strokes that would lie outside the new crown are left out. Wood stays as the scale models it; with `--twigs <regex>` the twig solids of the scale are replaced by the twigs of the finer scale, one per mass, each ring of a twig widened about its own centre to 1.2 smallest features across its flats where it is thinner (the bark surface of the scale then stays that of the finer one, as `volumes-thermal-coverage` asks) and the wood of each limb that carried or carries a twig is drawn from its solids too (a limb that lost its twig would otherwise keep the twig on paper); with `--wood <regex>` the wood solids of the finer scale that the scale left out and that are at least one smallest feature thick (a loft at its thickest section, as `volumes-feature` judges a tapering limb) are carried with their thermal reference and drawn (limbs under a crown that would hang free of its trunk). With `--plan-wood` the wood of every bone that the plan of the scale does not draw is drawn there from its solids under the crown, so a limb that reaches out of the generalised crown is on paper where the body has it.
 * What follows from the new crown is settled in the same pass: a mass that hangs free of the rest within the tolerance is drawn out on the side that faces its nearest neighbour until the two touch (a mass that hangs farther off, because what joined it was left out, is drawn out up to four tolerances, where the mass that was left out stood); a transpiration outlet whose centre lies outside the crown is set onto the nearest crown mass; a thermal region that only the replaced outlines named is named by the first crown outline; the arcs and leaf strokes of a foliage bone that would lie outside the crown are left out.
 *
 * Usage: bun typify.ts <slug> --scales 100,200,500 --out <json> [--in <json>] [--tol <features, default 5>] [--twigs <regex>] [--wood <regex>] [--keep <regex of soft ids left as they are>]
 * @see ./lib.ts
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts */
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { partGap, partsOf, touchingGroups, type Part } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🔗️connected/🟦️.ts";
import { Mask, referenceOf, type World } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { polyhedronFault } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { add, catalogFile, cross, dot, hull, len, meshGap, mul, nearestOnTriangle, pointsOf, r5, read, softIdsOf, sub, toLocal, worldOf, write, type Json, type V3 } from "./lib.ts";

const args = process.argv.slice(2);
const flag = (name: string): string | undefined => { const i = args.indexOf(name); return i < 0 ? undefined : args[i + 1]; };
const slug = args[0]!;
const scales = (flag("--scales") ?? "100,200,500").split(",").map(Number);
const { doc, indent } = read(flag("--in") ?? catalogFile(slug));
const asset = doc.asset as Json;
const tolFeatures = Number(flag("--tol") ?? 5);
const twigs = flag("--twigs") === undefined ? undefined : new RegExp(flag("--twigs")!);
const wood = flag("--wood") === undefined ? undefined : new RegExp(flag("--wood")!);
const keep = flag("--keep") === undefined ? undefined : new RegExp(flag("--keep")!);
const CIRCLE: Record<number, number> = { 100: 16, 200: 14, 500: 12 };
const FILL: Record<number, number> = { 100: 10, 200: 8, 500: 6 };

type Mass = { verbatim?: boolean; ids: string[]; bone: string; material: string; region: string; ref: Json; template: Json; points: V3[]; parts: { planes: [V3, number][] }[] };
const planesOf = (w: World): [V3, number][] => {
  const out: [V3, number][] = [];
  const p = pointsOf(w);
  for (let t = 0; t < w.indices.length; t += 3) {
    const [a, b, c] = [p[w.indices[t]!]!, p[w.indices[t + 1]!]!, p[w.indices[t + 2]!]!];
    const n = cross(sub(b, a), sub(c, a));
    const len = Math.hypot(...n);
    if (len > 1e-12) out.push([[n[0] / len, n[1] / len, n[2] / len], dot(n, a) / len]);
  }
  return out;
};
const deviation = (masses: readonly Mass[], stepM: number): number => {
  const points = masses.flatMap((m) => m.points);
  const tris = hull(points);
  const parts = masses.flatMap((m) => m.parts);
  let worst = 0;
  const probe = (q: V3): void => {
    let near = Infinity;
    for (const part of parts) {
      let out = 0;
      for (const [n, d] of part.planes) { const s = dot(n, q) - d; if (s > out) { out = s; if (out >= near) break; } }
      if (out < near) near = out;
      if (near <= 0) return;
    }
    if (near > worst) worst = near;
  };
  for (const [ia, ib, ic] of tris) {
    const [a, b, c] = [points[ia]!, points[ib]!, points[ic]!];
    const edge = Math.max(Math.hypot(...sub(a, b)), Math.hypot(...sub(b, c)), Math.hypot(...sub(c, a)));
    const n = Math.max(2, Math.min(24, Math.ceil(edge / stepM)));
    for (let i = 0; i <= n; i++) for (let j = 0; j <= n - i; j++) {
      const [u, v] = [i / n, j / n];
      probe([a[0] + (b[0] - a[0]) * u + (c[0] - a[0]) * v, a[1] + (b[1] - a[1]) * u + (c[1] - a[1]) * v, a[2] + (b[2] - a[2]) * u + (c[2] - a[2]) * v]);
    }
  }
  return worst;
};
const directions = (circle: number, fill: number): V3[] => {
  const out: V3[] = [];
  for (let k = 0; k < circle; k++) { const t = (2 * Math.PI * (k + 0.5)) / circle; out.push([Math.cos(t), Math.sin(t), 0], [0, Math.cos(t), Math.sin(t)], [Math.cos(t), 0, Math.sin(t)]); }
  out.push([1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]);
  for (let k = 0; k < fill; k++) { const y = 1 - (2 * (k + 0.5)) / fill; const r = Math.sqrt(1 - y * y); const t = k * Math.PI * (3 - Math.sqrt(5)); out.push([r * Math.cos(t), y, r * Math.sin(t)]); }
  return out;
};
const faceted = (points: readonly V3[], frame: { o: V3; u: V3; v: V3; w: V3 }, circle: number, fill: number): { vertices: V3[]; triangles: [number, number, number][] } => {
  for (let attempt = 0; attempt < 4; attempt++) {
    const chosen = new Map<string, V3>();
    for (const dir of directions(circle + attempt, fill + attempt)) {
      let best = points[0]!, top = -Infinity;
      for (const p of points) { const s = dot(dir, p); if (s > top) { top = s; best = p; } }
      const local = toLocal(frame, best).map(r5) as V3;
      chosen.set(local.join(","), local);
    }
    const list = [...chosen.values()];
    if (list.length < 4) continue;
    let tris: [number, number, number][];
    try { tris = hull(list, 1e-7); } catch { continue; }
    const usedIds = [...new Set(tris.flat())].sort((a, b) => a - b);
    const index = new Map(usedIds.map((id, k) => [id, k]));
    const vertices = usedIds.map((id) => list[id]!);
    const triangles = tris.map((t) => t.map((id) => index.get(id)!) as [number, number, number]);
    if (polyhedronFault(vertices, triangles) === null) return { vertices, triangles };
  }
  throw new Error("no valid faceting");
};

const stout = (s: Json): number => (s.kind === "loft" ? 2 * Math.max(...s.sections.map((x: Json) => Math.min(x.rx, x.ry))) : thin(s));
const thin = (s: Json): number => { if (s.kind === "loft") return 2 * Math.min(...s.sections.map((x: Json) => Math.min(x.rx, x.ry))); const e = [0, 1, 2].map((k) => Math.max(...s.vertices.map((p: V3) => p[k])) - Math.min(...s.vertices.map((p: V3) => p[k]))).sort((a, b) => a - b); return e[0]!; };
const report: string[] = [];
for (const d of scales) {
  const authored = Object.keys(asset.volumes).map(Number).sort((a, b) => a - b);
  const fineD = authored[authored.indexOf(d) - 1]!;
  const [volume, fineVolume] = [asset.volumes[String(d)], asset.volumes[String(fineD)]];
  const feature = (0.15 * d) / 1000;
  const tol = tolFeatures * feature;
  const { worlds: fineWorlds } = worldOf(asset, fineD);
  const { frames } = worldOf(asset, d);
  const [softFine, softOld] = [softIdsOf(asset, fineD), softIdsOf(asset, d)];
  const fineById = new Map((fineVolume.body as Json[]).map((s) => [s.id as string, s]));
  const refOf = new Map((fineVolume.thermal as Json[]).filter((s) => s.of !== undefined).map((s) => [s.of as string, s]));
  const kept = new Set((volume.body as Json[]).filter((s) => softOld.has(s.id) && keep?.test(s.id)).map((s) => s.id as string));
  const masses: Mass[] = fineWorlds.filter((w) => softFine.has(w.id) && !(keep?.test(w.id) && kept.has(w.id))).map((w) => ({ ids: [w.id], bone: w.bone!, material: w.material!, region: refOf.get(w.id)!.region, ref: refOf.get(w.id)!, template: fineById.get(w.id)!, points: pointsOf(w), parts: [{ planes: planesOf(w) }] }));
  const volumeOf = (points: readonly V3[], tris: readonly (readonly number[])[]): number => tris.reduce((s, [a, b, c]) => s + dot(points[a!]!, cross(points[b!]!, points[c!]!)) / 6, 0);
  let verbatim = 0;
  for (const m of masses) {
    const w = fineWorlds.find((x) => x.id === m.ids[0])!;
    const mesh = Math.abs(volumeOf(m.points, Array.from({ length: w.indices.length / 3 }, (_, k) => [w.indices[k * 3]!, w.indices[k * 3 + 1]!, w.indices[k * 3 + 2]!])));
    let convex = 0;
    try { convex = Math.abs(volumeOf(m.points, hull(m.points))); } catch { convex = Infinity; }
    if (!(convex <= 1.03 * mesh) || m.template.repeat !== undefined) { m.verbatim = true; verbatim++; }
  }
  const boxOf = (points: readonly V3[]): [V3, V3] => { const lo: V3 = [Infinity, Infinity, Infinity], hi: V3 = [-Infinity, -Infinity, -Infinity]; for (const p of points) for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k]!, p[k]!); hi[k] = Math.max(hi[k]!, p[k]!); } return [lo, hi]; };
  const boxes = masses.map((m) => boxOf(m.points));
  const outside = (m: Mass, q: V3, cap: number): number => { let out = 0; for (const [n, dd] of m.parts[0]!.planes) { const s = dot(n, q) - dd; if (s > out) { out = s; if (out >= cap) break; } } return out; };
  const near = masses.map((_, i) => masses.map((_, j) => j).filter((j) => j !== i && !masses[j]!.verbatim && masses[j]!.material === masses[i]!.material && [0, 1, 2].every((k) => boxes[i]![0][k]! <= boxes[j]![1][k]! + tol && boxes[j]![0][k]! <= boxes[i]![1][k]! + tol)));
  const samples = masses.map((m, i) => m.points.filter((q) => !near[i]!.some((j) => outside(masses[j]!, q, 1e-9) <= 0)));
  const alive = masses.map(() => true);
  const orphans = masses.map(() => [] as V3[]);
  const costOf = (i: number): number => {
    let worst = 0;
    for (const q of [...samples[i]!, ...orphans[i]!]) {
      let best = Infinity;
      for (const j of near[i]!) { if (!alive[j]) continue; const s = outside(masses[j]!, q, best); if (s < best) best = s; if (best <= 0) break; }
      if (best > worst) worst = best;
      if (worst > tol) return worst;
    }
    return worst;
  };
  const cost = masses.map((m, i) => (m.verbatim ? Infinity : costOf(i)));
  let omitted = 0;
  for (;;) {
    let pick = -1;
    for (let i = 0; i < masses.length; i++) if (alive[i] && cost[i]! <= tol && (pick < 0 || cost[i]! < cost[pick]!)) pick = i;
    if (pick < 0) break;
    alive[pick] = false;
    omitted++;
    for (const q of [...samples[pick]!, ...orphans[pick]!]) {
      let best = Infinity, owner = -1;
      for (const j of near[pick]!) { if (!alive[j]) continue; const s = outside(masses[j]!, q, Infinity); if (s < best) { best = s; owner = j; } }
      if (owner >= 0 && best > 0) orphans[owner]!.push(q);
    }
    for (const j of near[pick]!) if (alive[j]) cost[j] = costOf(j);
  }
  const all = masses.length;
  masses.splice(0, masses.length, ...masses.filter((_, i) => alive[i]));
  const byKey = new Map<string, Mass[][]>();
  for (const m of masses) { const key = m.verbatim ? `=${m.ids[0]}` : `${m.bone}|${m.material}|${m.region}`; byKey.set(key, [...(byKey.get(key) ?? []), [m]]); }
  let merges = 0;
  for (const groups of byKey.values()) {
    const cache = new Map<string, number>();
    const box = (g: Mass[]): [V3, V3] => { const lo: V3 = [Infinity, Infinity, Infinity], hi: V3 = [-Infinity, -Infinity, -Infinity]; for (const m of g) for (const p of m.points) for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k]!, p[k]!); hi[k] = Math.max(hi[k]!, p[k]!); } return [lo, hi]; };
    for (;;) {
      let best: [number, number, number] | undefined;
      const gb = groups.map(box);
      for (let i = 0; i < groups.length; i++) for (let j = i + 1; j < groups.length; j++) {
        if ([0, 1, 2].some((k) => gb[i]![0][k]! > gb[j]![1][k]! + tol || gb[j]![0][k]! > gb[i]![1][k]! + tol)) continue;
        const key = `${groups[i]!.map((m) => m.ids[0]).join("+")}|${groups[j]!.map((m) => m.ids[0]).join("+")}`;
        let dev = cache.get(key);
        if (dev === undefined) { dev = deviation([...groups[i]!, ...groups[j]!], tol / 2); cache.set(key, dev); }
        if (dev <= tol && (best === undefined || dev < best[2])) best = [i, j, dev];
      }
      if (best === undefined) break;
      groups[best[0]] = [...groups[best[0]]!, ...groups[best[1]]!];
      groups.splice(best[1], 1);
      merges++;
    }
  }
  const body: Json[] = (volume.body as Json[]).filter((s) => (!softOld.has(s.id) || kept.has(s.id)) && !twigs?.test(s.id));
  const removed = new Set((volume.body as Json[]).filter((s) => !body.includes(s)).map((s) => s.id as string));
  const fresh: { solid: Json; ref: Json; world: V3[] }[] = [];
  const timber: Json[] = [];
  const facetedIds = new Set<string>();
  if (wood !== undefined) for (const s of fineVolume.body as Json[]) {
    if (!wood.test(s.id) || softFine.has(s.id) || body.some((b) => b.id === s.id) || (s.kind !== "loft" && s.kind !== "polyhedron") || stout(s) < feature) continue;
    const copy = JSON.parse(JSON.stringify(s)) as Json;
    body.push(copy);
    timber.push(copy);
  }
  const taken = new Set(body.map((s) => s.id as string));
  for (const groups of byKey.values()) for (const group of groups) {
    const first = group[0]!;
    const points = group.flatMap((m) => m.points);
    if (first.verbatim) {
      if (taken.has(first.ids[0]!)) throw new Error(`id ${first.ids[0]} is taken`);
      taken.add(first.ids[0]!);
      fresh.push({ solid: JSON.parse(JSON.stringify(first.template)), ref: { ...first.ref }, world: points });
      continue;
    }
    const size = Math.sqrt(group.length);
    const { vertices, triangles } = faceted(points, frames[first.bone]!, Math.round(CIRCLE[d]! * Math.min(1.5, size)), Math.round(FILL[d]! * Math.min(1.5, size)));
    let id = first.ids[0]!;
    while (taken.has(id)) id = `${id}-m`;
    taken.add(id);
    facetedIds.add(id);
    const { id: _i, kind: _k, vertices: _v, triangles: _t, transform: _x, bone: _b, ...rest } = first.template;
    for (const key of Object.keys(rest)) if (!["material", "role", "tone", "tags", "texture"].includes(key)) delete rest[key];
    fresh.push({ solid: { id, kind: "polyhedron", bone: first.bone, ...rest, vertices, triangles }, ref: { ...first.ref, id: `th-${id}`, of: id }, world: points });
  }
  let carried = 0;
  let leastM = 0;
  const twigged = new Set<string>(twigs === undefined ? [] : (volume.body as Json[]).filter((b) => twigs.test(b.id)).map((b) => `${b.bone}|${b.material}`));
  if (twigs !== undefined) {
    const oldTwigs = (volume.body as Json[]).filter((s) => twigs.test(s.id));
    const least = 1.2 * feature;
    leastM = least;
    const twigRef = oldTwigs.length === 0 ? undefined : (volume.thermal as Json[]).find((s) => s.of === oldTwigs[0]!.id);
    const fineTwigs = fineWorlds.filter((w) => twigs.test(w.id));
    const centre = (pts: V3[]): V3 => [0, 1, 2].map((k) => pts.reduce((s, p) => s + p[k]!, 0) / pts.length) as V3;
    const fineMasses = masses.map((m) => ({ id: m.ids[0]!, c: centre(m.points) }));
    const groupOf = new Map<string, string>();
    for (const groups of byKey.values()) for (const group of groups) for (const m of group) groupOf.set(m.ids[0]!, group[0]!.ids[0]!);
    const done = new Set<string>();
    for (const w of fineTwigs) {
      const pts = pointsOf(w);
      let far = pts[0]!, reach = -1;
      const host = frames[w.bone!]!;
      for (const p of pts) { const s = Math.hypot(...sub(p, host.o)); if (s > reach) { reach = s; far = p; } }
      let nearest: string | undefined, gap = Infinity;
      for (const m of fineMasses) { const s = Math.hypot(...sub(m.c, far)); if (s < gap) { gap = s; nearest = m.id; } }
      const group = nearest === undefined ? undefined : groupOf.get(nearest);
      if (group === undefined || done.has(group)) continue;
      const source = fineById.get(w.id)!;
      if (source.kind === "loft") {
        const have = thin(source);
        done.add(group);
        body.push(have >= least ? JSON.parse(JSON.stringify(source)) : { ...source, sections: source.sections.map((x: Json) => ({ ...x, rx: Math.max(x.rx, r5(least / 2)), ry: Math.max(x.ry, r5(least / 2)) })) });
        const ref = (fineVolume.thermal as Json[]).find((s) => s.of === w.id) ?? twigRef;
        if (ref !== undefined) fresh.push({ solid: undefined, ref: { ...ref, id: `th-${w.id}`, of: w.id }, world: [] });
        carried++;
        continue;
      }
      const local = (source.vertices as V3[]).map((p) => [...p] as V3);
      const size = (local.length - 2) / 3;
      if (!Number.isInteger(size) || size < 3) throw new Error(`twig ${w.id} is no tube of three rings and two cap centres`);
      done.add(group);
      const vertices = [...[0, 1, 2].flatMap((r) => {
        const ring = local.slice(r * size, (r + 1) * size);
        const c = centre(ring);
        const grow = Math.max(1, least / (2 * Math.cos(Math.PI / size) * Math.min(...ring.map((p) => Math.hypot(...sub(p, c))))));
        return ring.map((p) => [0, 1, 2].map((k) => r5(c[k]! + (p[k]! - c[k]!) * grow)) as V3);
      }), ...local.slice(3 * size)];
      if (source.transform !== undefined) throw new Error(`twig ${w.id} has a transform`);
      if (polyhedronFault(vertices, source.triangles) !== null) continue;
      body.push({ ...source, vertices });
      const ref = (fineVolume.thermal as Json[]).find((s) => s.of === w.id) ?? twigRef;
      if (ref !== undefined) fresh.push({ solid: undefined, ref: { ...ref, id: `th-${w.id}`, of: w.id }, world: [] });
      carried++;
    }
  }
  for (const f of fresh) if (f.solid !== undefined) body.push(f.solid);
  volume.body = body;
  const lobes = fresh.filter((f) => f.solid !== undefined);
  const touch = 0.2 * feature;
  const movable = new Set(lobes.filter((f) => facetedIds.has(f.solid.id)).map((f) => f.solid.id as string));
  let joined = 0, drawnOut = 0, farJoined = 0;
  const hanging: string[] = [];
  for (let round = 0; round < 60; round++) {
    const { worlds } = worldOf(asset, d);
    const parts = partsOf(worlds, body.map((s) => s.repeat?.count ?? 1));
    const groups = touchingGroups(parts, touch);
    hanging.length = 0;
    let moved = false;
    for (let g = 1; g < groups.count; g++) {
      const own = parts.map((_, i) => i).filter((i) => groups.group[i] === g);
      if (own.some((i) => parts[i]!.min[1] <= touch)) continue;
      let best: { gap: number; self: Part; other: Part } | undefined;
      for (const reach of [tol, 4 * tol]) {
        for (const i of own) for (let j = 0; j < parts.length; j++) {
          if (groups.group[j] === g) continue;
          const [a, b] = [parts[i]!, parts[j]!];
          if (!movable.has(a.id) && !movable.has(b.id)) continue;
          const gap = partGap(a, b, Math.min(reach, best?.gap ?? Infinity));
          if (gap < (best?.gap ?? Infinity)) best = movable.has(a.id) ? { gap, self: a, other: b } : { gap, self: b, other: a };
        }
        if (best !== undefined) break;
      }
      if (best !== undefined && best.gap > tol) farJoined++;
      if (best === undefined) { hanging.push(`${parts[own[0]!]!.id}${own.length > 1 ? ` (+${own.length - 1})` : ""}`); continue; }
      const [self, other] = [worlds.find((w) => w.id === best!.self.id)!, worlds.find((w) => w.id === best!.other.id)!];
      const near = meshGap(self, other);
      const dir = mul(sub(near.b, near.a), 1 / Math.max(near.gap, 1e-9));
      const points = pointsOf(self);
      const along = points.map((q) => dot(q, dir));
      const [lo, hi] = [Math.min(...along), Math.max(...along)];
      const mid = (lo + hi) / 2;
      const pull = (near.gap + touch) / Math.max((dot(near.a, dir) - mid) / (hi - mid), 0.2);
      const solid = body.find((s) => s.id === self.id)!;
      const vertices = points.map((q, k) => toLocal(frames[self.bone!]!, add(q, mul(dir, pull * Math.max(0, (along[k]! - mid) / (hi - mid))))).map(r5) as V3);
      if (polyhedronFault(vertices, solid.triangles) !== null) { hanging.push(`${self.id} (no valid polyhedron when drawn out)`); continue; }
      solid.vertices = vertices;
      joined++;
      drawnOut = Math.max(drawnOut, pull);
      moved = true;
    }
    if (!moved) break;
  }
  const refs = timber.map((s) => ({ ...(refOf.get(s.id) ?? (() => { throw new Error(`${s.id} has no thermal reference at 1:${fineD}`); })()) }));
  const standsFor = (s: Json): boolean => refs.some((r, k) => r.id === s.id || (s.of === undefined && s.bone === timber[k]!.bone && s.region === r.region && s.kind === timber[k]!.kind));
  volume.thermal = [...(volume.thermal as Json[]).filter((s) => (s.of === undefined || !removed.has(s.of)) && !standsFor(s)), ...refs, ...fresh.map((f) => f.ref)];
  const emitters = new Set((asset.thermal.emitters as Json[]).map((e) => e.id as string));
  const isOutlet = (s: Json): boolean => s.of === undefined && ((s.tags ?? []) as string[]).some((tag) => emitters.has(tag));
  const crown = (worldOf(asset, d).worlds as readonly World[]).filter((w) => lobes.some((f) => f.solid.id === w.id) || kept.has(w.id)).map((w) => ({ w, p: pointsOf(w), planes: planesOf(w), convex: movable.has(w.id) }));
  let reset = 0, resetFar = 0;
  if ((volume.thermal as Json[]).some(isOutlet) && crown.length > 0) {
    const outletWorlds = worldOf(asset, d, "thermal").worlds as readonly World[];
    for (const s of volume.thermal as Json[]) {
      if (!isOutlet(s)) continue;
      const pts = pointsOf(outletWorlds.find((w) => w.id === s.id)!);
      const c = [0, 1, 2].map((k) => (Math.min(...pts.map((q) => q[k]!)) + Math.max(...pts.map((q) => q[k]!))) / 2) as V3;
      if (crown.some((m) => m.convex && m.planes.every(([n, e]) => dot(n, c) - e <= 0))) continue;
      let gap = Infinity, at = c;
      for (const m of crown) for (let k = 0; k < m.w.indices.length; k += 3) {
        const q = nearestOnTriangle(c, m.p[m.w.indices[k]!]!, m.p[m.w.indices[k + 1]!]!, m.p[m.w.indices[k + 2]!]!);
        const g = len(sub(c, q));
        if (g < gap) { gap = g; at = q; }
      }
      if (gap < 1e-6) continue;
      const [move, frame] = [sub(at, c), frames[s.bone]!];
      s.transform = { ...(s.transform ?? {}), translation: add((s.transform?.translation ?? [0, 0, 0]) as V3, [dot(move, frame.u), dot(move, frame.v), dot(move, frame.w)]).map(r5) };
      reset++;
      resetFar = Math.max(resetFar, gap);
    }
  }
  const softMaterials = new Set([...masses.map((m) => m.material), ...(volume.body as Json[]).filter((s) => kept.has(s.id)).map((s) => s.material as string)]);
  const state = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
  const geometry = asset.representations[String(d)].geometry as Record<string, Json[]>;
  const newWorlds = (worldOf(asset, d).worlds as readonly World[]).filter((w) => lobes.some((f) => f.solid.id === w.id) || kept.has(w.id));
  let strokesLeft = 0, planWood = 0;
  const softBones = new Set([...masses.map((m) => m.bone)].filter((bone) => !body.some((s) => s.bone === bone && !softMaterials.has(s.material))));
  const fineGeometry = asset.representations[String(fineD)].geometry as Record<string, Json[]>;
  const regionsNamed: string[] = [];
  for (const view of Object.keys(geometry)) {
    const shapes = geometry[view]!;
    const isSoft = (s: Json): boolean => softMaterials.has(s.material) && ["body", "detail"].includes(s.role) && !(s.kind === "body");
    const isWood = (s: Json): boolean => twigs !== undefined && s.role === "body" && s.filled !== false && !softMaterials.has(s.material) && s.kind !== "body" && (twigged.has(`${s.bone}|${s.material}`) || (volume.body as Json[]).some((b) => b.bone === s.bone && b.material === s.material && twigs.test(b.id))) && (volume.body as Json[]).some((b) => b.bone === s.bone && b.material === s.material);
    const old = shapes.filter(isSoft);
    const common = (s: Json): Json => Object.fromEntries(["role", "z", "filled", "tone", "region", "material", "hatch"].filter((k) => s[k] !== undefined).map((k) => [k, s[k]]));
    const next: Json[] = [];
    const ids = new Set(shapes.filter((s) => !isSoft(s) && !isWood(s)).map((s) => s.id as string));
    const name = (base: string): string => { let id = base; while (ids.has(id)) id = `${id}-b`; ids.add(id); return id; };
    const keys = new Map<string, Json[]>();
    for (const s of [...lobes.map((f) => f.solid), ...(volume.body as Json[]).filter((b) => kept.has(b.id))]) { const key = `${s.bone}|${s.material}`; keys.set(key, [...(keys.get(key) ?? []), s]); }
    const emitted = new Set<string>();
    const emit = (bone: string, material: string, at: Json | undefined): Json | undefined => {
      const key = `${bone}|${material}`;
      if (emitted.has(key) || !keys.has(key)) return undefined;
      emitted.add(key);
      const filled = old.filter((s) => s.role === "body" && s.filled !== false);
      const finer = (fineGeometry[view] ?? []).filter((s) => s.bone === bone && s.material === material && s.role === "body" && s.filled !== false).sort((a, b) => (a.z ?? 0) - (b.z ?? 0))[0];
      const like = at ?? filled.find((s) => s.material === material) ?? filled[0]!;
      const painted = finer !== undefined && String(finer.id).startsWith("crown-") ? Object.fromEntries(["z", "tone"].filter((k) => finer[k] !== undefined).map((k) => [k, finer[k]])) : {};
      const region = lobes.find((f) => f.solid.bone === bone && f.solid.material === material)?.ref.region ?? like.region;
      return { kind: "body", id: name(`crown-${bone}-${region}`), bone, ...common(like), ...painted, role: "body", filled: true, material, region, of: keys.get(key)!.map((s) => s.id) };
    };
    for (const s of shapes) {
      if (isSoft(s)) { if (s.role === "body" && s.filled !== false) { const made = emit(s.bone, s.material, s); if (made !== undefined) next.push(made); } continue; }
      if (isWood(s)) { next.push({ kind: "body", id: s.id, bone: s.bone, ...common(s), of: (volume.body as Json[]).filter((b) => b.bone === s.bone && b.material === s.material && !softMaterials.has(b.material)).map((b) => b.id) }); continue; }
      next.push(s);
    }
    for (const key of keys.keys()) { const [bone, material] = key.split("|") as [string, string]; const made = emit(bone, material, undefined); if (made !== undefined) next.push(made); }
    const beams = new Map<string, Json[]>();
    for (const s of timber) { const key = `${s.bone}|${s.material}`; beams.set(key, [...(beams.get(key) ?? []), s]); }
    for (const [key, solids] of beams) {
      const [bone, material] = key.split("|") as [string, string];
      const like = [fineGeometry[view]!, fineGeometry.elevation!].flatMap((list) => list.filter((s) => s.bone === bone && s.material === material && s.role === "body" && s.filled !== false))[0];
      if (like === undefined) throw new Error(`no outline of ${bone} at 1:${fineD} to draw the carried wood like`);
      const at = next.findIndex((s) => softMaterials.has(s.material));
      next.splice(at < 0 ? next.length : at, 0, { kind: "body", id: name(like.id), bone, ...common(like), of: solids.map((s) => s.id) });
    }
    if (view === "plan" && args.includes("--plan-wood")) {
      const wooden = new Map<string, Json[]>();
      for (const b of volume.body as Json[]) if (!softMaterials.has(b.material)) wooden.set(b.bone, [...(wooden.get(b.bone) ?? []), b]);
      const crownZ = next.filter((s) => softMaterials.has(s.material) && typeof s.z === "number").map((s) => s.z as number);
      for (const [bone, solids] of wooden) {
        if (next.some((s) => s.bone === bone && s.role === "body" && s.filled !== false && !softMaterials.has(s.material))) continue;
        const like = [geometry.elevation!, fineGeometry.elevation!].flat().find((s) => s.bone === bone && s.role === "body" && s.filled !== false && !softMaterials.has(s.material));
        if (like === undefined) continue;
        const at = next.findIndex((s) => softMaterials.has(s.material));
        next.splice(at < 0 ? next.length : at, 0, { kind: "body", id: name(like.id), bone, ...common(like), ...(crownZ.length > 0 ? { z: r5(Math.min(...crownZ) - 0.01) } : {}), of: solids.map((b) => b.id) });
        planWood++;
      }
    }
    const namedBy = (list: readonly Json[]): Set<string> => new Set(list.flatMap((s) => [...(s.region === undefined ? [] : [s.region as string]), ...((s.regions ?? []) as string[])]));
    const lost = [...namedBy(shapes)].filter((region) => !namedBy(next).has(region));
    if (lost.length > 0) {
      const first = next.find((s) => s.kind === "body" && softMaterials.has(s.material) && s.region !== undefined);
      if (first === undefined) throw new Error(`no crown outline in the ${view} of 1:${d} to name ${lost.join(", ")}`);
      first.regions = [first.region, ...lost];
      delete first.region;
      for (const region of lost) if (!regionsNamed.includes(region)) regionsNamed.push(region);
    }
    const cut = referenceOf(view as never, newWorlds, undefined).cut;
    const box = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
    for (const g of cut) for (const ring of g) for (const p of ring) { box.minX = Math.min(box.minX, p.x); box.maxX = Math.max(box.maxX, p.x); box.minY = Math.min(box.minY, p.y); box.maxY = Math.max(box.maxY, p.y); }
    const mask = new Mask({ minX: box.minX - 1, minY: box.minY - 1, maxX: box.maxX + 1, maxY: box.maxY + 1 }, feature);
    for (const g of cut) mask.fill(g, true);
    const evaluated = new Map((state.shapes[view as never] as readonly { shape: Json; rings: { x: number; y: number }[][] }[]).map((item) => [item.shape.id as string, item.rings]));
    geometry[view] = next.filter((s) => {
      if (!((s.role === "texture" && softMaterials.has(s.material)) || (["detail", "texture"].includes(s.role) && s.filled === false && softBones.has(s.bone) && (s.material === undefined || softMaterials.has(s.material))))) return true;
      const rings = evaluated.get(s.id);
      const inside = rings !== undefined && rings.every((ring) => ring.every((p) => mask.has(p.x, p.y)));
      if (!inside) strokesLeft++;
      return inside;
    });
  }
  const count = (list: Json[]): number => list.length;
  const tris = (list: Json[]): number => list.reduce((s, b) => s + (b.triangles?.length ?? 0), 0);
  const mmOf = (x: number): string => `${Math.round(x * 1000)} mm`;
  const en = `Crown at 1:${d}: the crown of 1:${fineD} typified, not drawn anew, so that every scale shows the same tree. Its ${all} crown masses (foliage and what it carries) stay where they are; ${omitted} that rise at most ${mmOf(tol)} out of their neighbours of the same region are left out, and ${merges} times two neighbours on the same limb whose common convex envelope bulges at most ${mmOf(tol)} beyond them (${tolFeatures} smallest features) became that envelope, which leaves ${lobes.length} masses, each faceted anew at its outline corners in the three views${verbatim === 0 ? "" : ` (${verbatim} masses that are no convex bodies are carried as they are)`}${twigs === undefined ? "" : `; ${carried} twigs of 1:${fineD} reach into them, the thinner ones are below what this scale models`}${timber.length === 0 ? "" : `; ${timber.length} wood solids of 1:${fineD} that this scale had left out and that are at least ${mmOf(feature)} thick are carried, so that the crown hangs on its limbs`}${joined === 0 ? "" : `; ${joined} times a mass that then hung free of the rest is drawn out on the side that faces its nearest neighbour, by at most ${mmOf(drawnOut)}, until the two touch`}${reset === 0 ? "" : `; ${reset} transpiration outlets whose centre lay outside this crown are set onto the nearest crown mass, at most ${mmOf(resetFar)} away`}. The drawing shows these masses as the projection of the body (one shape per limb and foliage region)${strokesLeft === 0 ? "" : `; ${strokesLeft} leaf strokes that would lie outside the crown are left out`}. Body ${count(volume.body)} solids.`;
  const de = `Krone in 1:${d}: die Krone von 1:${fineD} typisiert, nicht neu gezeichnet, damit jeder Maßstab denselben Baum zeigt. Ihre ${all} Kronenmassen (Laub und was es trägt) bleiben an ihrem Ort; ${omitted}, die höchstens ${mmOf(tol)} aus ihren Nachbarn derselben Region ragen, entfallen, und ${merges}-mal wurden zwei Nachbarn am selben Ast, deren gemeinsame konvexe Hülle höchstens ${mmOf(tol)} über sie hinausragt (${tolFeatures} kleinste Merkmale), zu dieser Hülle, es bleiben ${lobes.length} Massen, jede neu facettiert an ihren Umrissecken in den drei Ansichten${verbatim === 0 ? "" : ` (${verbatim} Massen, die keine konvexen Körper sind, sind unverändert übernommen)`}${twigs === undefined ? "" : `; ${carried} Zweige von 1:${fineD} reichen in sie hinein, die dünneren liegen unter dem, was dieser Maßstab modelliert`}${timber.length === 0 ? "" : `; ${timber.length} Holzkörper von 1:${fineD}, die dieser Maßstab weggelassen hatte und die mindestens ${mmOf(feature)} dick sind, sind übernommen, damit die Krone an ihren Ästen hängt`}${joined === 0 ? "" : `; ${joined}-mal ist eine Masse, die danach frei neben dem Rest hing, auf der Seite, die ihrem nächsten Nachbarn zugewandt ist, um höchstens ${mmOf(drawnOut)} ausgezogen, bis sich beide berühren`}${reset === 0 ? "" : `; ${reset} Transpirationsauslässe, deren Mitte außerhalb dieser Krone lag, sind auf die nächste Kronenmasse gesetzt, höchstens ${mmOf(resetFar)} entfernt`}. Die Zeichnung zeigt diese Massen als Projektion des Körpers (eine Form je Ast und Laubregion)${strokesLeft === 0 ? "" : `; ${strokesLeft} Blattstriche, die außerhalb der Krone lägen, entfallen`}. Körper ${count(volume.body)} Körper.`;
  const outlets = (volume.thermal as Json[]).filter(isOutlet).length;
  const inner = (volume.thermal as Json[]).filter((s) => s.of === undefined).length - outlets;
  const rest = volume.body.length - lobes.length - kept.size - carried - timber.length;
  const num = (x: number): string => String(x).replace(".", ",");
  const bodyEn = `Body at 1:${d} (smallest feature ${Number((feature * 1000).toFixed(1))} mm): ${rest} solids of wood and other parts as this scale models them${carried === 0 ? "" : `, ${carried} twigs carried from 1:${fineD}`}${timber.length === 0 ? "" : `, ${timber.length} wood solids carried from 1:${fineD}`}${kept.size === 0 ? "" : `, ${kept.size} crown masses of this scale kept as they were`} and ${lobes.length} crown masses typified from 1:${fineD}; ${volume.body.length} solids in all. Thermal: ${volume.thermal.length} solids, every body solid by reference with its region${inner === 0 ? "" : `, ${inner} solids of their own for what has no body solid`} and ${outlets} transpiration outlets. Structure: ${volume.structure.length} solids.`;
  const bodyDe = `Körper in 1:${d} (kleinstes Merkmal ${num(Number((feature * 1000).toFixed(1)))} mm): ${rest} Körper aus Holz und anderen Teilen, wie dieser Maßstab sie modelliert${carried === 0 ? "" : `, ${carried} aus 1:${fineD} übernommene Zweige`}${timber.length === 0 ? "" : `, ${timber.length} aus 1:${fineD} übernommene Holzkörper`}${kept.size === 0 ? "" : `, ${kept.size} unverändert belassene Kronenmassen dieses Maßstabs`} und ${lobes.length} aus 1:${fineD} typisierte Kronenmassen; insgesamt ${volume.body.length} Körper. Thermik: ${volume.thermal.length} Körper, jeder Body-Körper als Verweis mit seiner Region${inner === 0 ? "" : `, ${inner} eigene Körper für das, was keinen Body-Körper hat,`} und ${outlets} Transpirationsauslässe. Tragwerk: ${volume.structure.length} Körper.`;
  const budgetEn = ` At 1:${d} the crown masses are the typified ones of the crown decision, faceted at their outline corners.`;
  const budgetDe = ` In 1:${d} sind die Kronenmassen die typisierten der Kronenentscheidung, facettiert an ihren Umrissecken.`;
  volume.decisions = [{ en: bodyEn, de: bodyDe }, ...(volume.decisions as Json[]).filter((t) => !/^(Crown at 1:|Body at 1:|Lists at 1:|Every wood section and lobe)/.test(t.en)).map((t) => (t.en.startsWith("Budget:") && !t.en.endsWith(budgetEn) ? { en: t.en + budgetEn, de: t.de + budgetDe } : t)), { en, de }];
  const told = asset.representations[String(d)].decisions as Record<string, { en: string; de: string }>;
  const outlines = Math.max(...Object.values(geometry).map((shapes) => shapes.filter((s) => s.kind === "body" && softMaterials.has(s.material)).length));
  told.silhouette = { en: `At 1:${d} (1 m is ${num(1000 / d).replace(",", ".")} mm) the drawings are the true views of the 1:${d} body: the crown of 1:${fineD} typified into ${lobes.length + kept.size} masses over the wood this scale models, so the outline follows that of 1:${fineD} within ${mmOf(tol)}.`, de: `Bei 1:${d} (1 m sind ${num(1000 / d)} mm) sind die Zeichnungen die wahren Ansichten des Körpers von 1:${d}: die Krone von 1:${fineD}, typisiert zu ${lobes.length + kept.size} Massen über dem Holz, das dieser Maßstab modelliert, der Umriss folgt dem von 1:${fineD} innerhalb von ${mmOf(tol)}.` };
  told.retained = { en: `Retained: the wood outlines of this scale and up to ${outlines} crown outlines per view (one per carrying bone and material), each the projection of its solids and painted in the depth order of the view.`, de: `Beibehalten: die Holzumrisse dieses Maßstabs und bis zu ${outlines} Kronenumrisse je Ansicht (je tragendem Knochen und Material einer), jeder die Projektion seiner Körper und in der Tiefenfolge der Ansicht gemalt.` };
  told.merged = { en: `Merged: the crown masses of one bone and material are one outline; ${merges} pairs of neighbouring masses became their common envelope.`, de: `Zusammengefasst: die Kronenmassen eines Knochens und Materials sind ein Umriss; ${merges} Paare benachbarter Massen wurden zu ihrer gemeinsamen Hülle.` };
  if (regionsNamed.length > 0 && told.overlays !== undefined && !told.overlays.en.includes("first crown outline")) told.overlays = { en: `${told.overlays.en} The first crown outline also names ${regionsNamed.map((r) => `"${r}"`).join(", ")}, which the crown hides.`, de: `${told.overlays.de} Der erste Kronenumriss nennt auch ${regionsNamed.map((r) => `"${r}"`).join(", ")}, was die Krone verdeckt.` };
  if (told.omitted !== undefined && !told.omitted.en.includes("crown masses that rise")) {
    const thin = carried === 0 ? "" : ` beyond the one twig per crown mass (carried from 1:${fineD}, at least ${mmOf(leastM)} thick)`;
    const dunn = carried === 0 ? "" : ` über den einen Trieb je Kronenmasse hinaus (von 1:${fineD} übernommen, mindestens ${mmOf(leastM)} dick)`;
    told.omitted = { en: told.omitted.en.replace(/^Omitted: /, `Omitted: ${omitted} crown masses that rise at most ${mmOf(tol)} out of their neighbours; `).replace(/\b(twigs?|shoots?)\b/, `$1${thin}`), de: told.omitted.de.replace(/^Weggelassen: /, `Weggelassen: ${omitted} Kronenmassen, die höchstens ${mmOf(tol)} aus ihren Nachbarn ragen; `).replace(/\b(Triebe|Zweige)\b/, `$1${dunn}`) };
  }
  report.push(`${slug} 1:${d} from 1:${fineD}: masses ${all} -> ${lobes.length} (${verbatim} carried as they are, ${omitted} omitted, ${merges} merges, tol ${mmOf(tol)}), twigs carried ${carried}, wood carried ${timber.length}, joined ${joined} (at most ${mmOf(drawnOut)}, ${farJoined} from beyond the tolerance)${hanging.length === 0 ? "" : `, STILL HANGING ${hanging.join(", ")}`}, outlets set ${reset} (at most ${mmOf(resetFar)}), regions named ${regionsNamed.join(",") || "-"}, strokes left out ${strokesLeft}, wood drawn in the plan ${planWood}; body ${count(fineVolume.body)} solids ${tris(fineVolume.body)} tris -> ${count(volume.body)} solids ${tris(volume.body)} tris`);
}
write(flag("--out")!, doc, indent);
console.log(report.join("\n"));
