/** 🌲 Stone pine. (1) Limb bark: the region stated 18.82 m², the 1:50 body carries 27.37 m² (limbs, the branches under the plates and their side branches); the region now states the surface of the finest body. (2) 1:50: the joint at the foot of the bole and the mass of the middle bole were wider than the bole; they take the size they have at 1:100. (3) 1:100: the branches under the plates lay up to 0.4 m beside those of 1:50 and began beside the limb that carries them; body, member and drawing of each now run on the centre line of 1:50, the side branches move with them; the members of 1:200 follow the same lines. Where the member of a branch still ends beside the member of its limb (the coarser limb of 1:200), a joint stands in the gap between the two, so the load path is closed. (4) 1:200: the body had no branch under six of its plates, so one plate hung free and the members of the branches showed outside the body; the six branches of 1:100 are part of the body (never thinner than the feature), of the thermal list and of the drawing. (5) 1:500: the body runs every limb straight through to the centre of its plate; the member of the limb is cut at the joint of the plate and its outer part is the member of the plate bone, so the members follow the body; the member of the lower bole no longer runs below the body. Usage: bun cure-stone-pine.ts <out json>
 * @see ./lib.ts */
import { polyhedronExtents, polyhedronFault } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { partGap, partsOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🔗️connected/🟦️.ts";
import { add, catalogFile, cross, dot, len, meshGap, mul, r5, read, sub, toLocal, toWorld, worldOf, write, type Frame, type Json, type V3 } from "./lib.ts";

const { doc, indent } = read(catalogFile("stone-pine"));
const asset = doc.asset;
const SIDES = ["w1", "e1", "w2", "e2", "w3", "e3"];
const find = (d: number, list: string, id: string): Json => { const s = (asset.volumes[String(d)][list] as Json[]).find((x) => x.id === id); if (s === undefined) throw new Error(`no ${id} in ${list} of 1:${d}`); return s; };
const tube = (s: Json): { n: number; k: number } => { const n = s.triangles[0][2] - s.triangles[0][0]; const k = (s.vertices.length - 2) / n; if (!Number.isInteger(k) || s.triangles[0][0] !== 0 || s.triangles[0][1] !== 1) throw new Error(`${s.id} is no ring tube`); return { n, k }; };
const ring = (s: Json, i: number): V3[] => { const { n } = tube(s); return (s.vertices as V3[]).slice(i * n, (i + 1) * n); };
const centre = (ps: V3[]): V3 => mul(ps.reduce((t, p) => add(t, p), [0, 0, 0] as V3), 1 / ps.length);
const check = (s: Json): void => { const fault = polyhedronFault(s.vertices, s.triangles); if (fault !== null) throw new Error(`${s.id}: ${JSON.stringify(fault)}`); };
const nearestOnLine = (line: V3[], p: V3): { at: V3; i: number; t: number; gap: number } => {
  let best = { at: line[0]!, i: 0, t: 0, gap: Infinity };
  for (let i = 0; i + 1 < line.length; i++) { const e = sub(line[i + 1]!, line[i]!); const t = Math.min(1, Math.max(0, dot(sub(p, line[i]!), e) / dot(e, e))); const at = add(line[i]!, mul(e, t)); const gap = len(sub(p, at)); if (gap < best.gap) best = { at, i, t, gap }; }
  return best;
};
const bands = (s: Json, rings: number): number[][] => {
  const { n, k } = tube(s);
  const V = s.vertices.length;
  const tris = s.triangles as number[][];
  const band = tris.filter((t) => t.every((x) => x < 2 * n));
  const start = tris.filter((t) => t.includes(V - 2));
  const end = tris.filter((t) => t.includes(V - 1));
  const N = rings * n + 2;
  return [...Array.from({ length: rings - 1 }, (_, i) => band.map((t) => t.map((x) => x + i * n))).flat(), ...start.map((t) => t.map((x) => (x === V - 2 ? N - 2 : x))), ...end.map((t) => t.map((x) => (x === V - 1 ? N - 1 : x - (k - 1) * n + (rings - 1) * n)))];
};

(asset.thermal.regions as Json[]).find((r) => r.id === "limb-bark")!.areaM2 = 27.37;

for (const id of ["joint-trunk-1", "mass-trunk-2"]) {
  const [fine, coarse] = [find(50, "structure", id), find(100, "structure", id)];
  const half = (s: Json, k: number): number => Math.max(...(s.vertices as V3[]).map((p) => Math.abs(p[k]!)));
  const f = [0, 1, 2].map((k) => Math.min(1, half(coarse, k) / half(fine, k)));
  fine.vertices = (fine.vertices as V3[]).map((p) => p.map((x, k) => r5(x * f[k]!)));
  check(fine);
}

const lineOf = (d: number, list: "body" | "structure", id: string): { c: V3; e1: V3; e2: V3; r: number }[] => {
  const solid = find(d, list, id);
  const { n, k } = tube(solid);
  const world = worldOf(asset, d, list).worlds.find((w) => w.id === id)!;
  const points = Array.from({ length: world.positions.length / 3 }, (_, i) => [world.positions[i * 3]!, world.positions[i * 3 + 1]!, world.positions[i * 3 + 2]!] as V3);
  return Array.from({ length: k }, (_, i) => {
    const ps = points.slice(i * n, (i + 1) * n);
    const c = centre(ps);
    const a = sub(ps[0]!, c);
    const e1 = mul(a, 1 / len(a));
    const side = ps.map((q) => sub(q, c)).map((q) => sub(q, mul(e1, dot(q, e1)))).reduce((best, q) => (len(q) > len(best) ? q : best));
    const turn = dot(cross(e1, sub(ps[1]!, c)), cross(e1, side)) < 0 ? -1 : 1;
    return { c, e1, e2: mul(side, turn / len(side)), r: ps.reduce((t, q) => t + len(sub(q, c)), 0) / n };
  });
};
const chosen = (line: readonly { c: V3 }[], k: number): number[] => {
  const inner = Array.from({ length: line.length - 2 }, (_, i) => i + 1);
  let best: number[] = [], least = Infinity;
  const pick = (from: number, taken: number[]): void => {
    if (taken.length === k - 2) {
      const ids = [0, ...taken, line.length - 1];
      const worst = Math.max(0, ...inner.filter((i) => !ids.includes(i)).map((i) => nearestOnLine(ids.map((j) => line[j]!.c), line[i]!.c).gap));
      if (worst < least) { least = worst; best = ids; }
      return;
    }
    for (let i = from; i < inner.length; i++) pick(i + 1, [...taken, inner[i]!]);
  };
  pick(0, []);
  return best;
};
const retube = (target: Json, frame: Frame, line: readonly { c: V3; e1: V3; e2: V3; r: number }[]): void => {
  const { n, k } = tube(target);
  const rings = chosen(line, k).map((i) => line[i]!);
  for (const turn of [1, -1]) {
    const world = rings.map((ring) => Array.from({ length: n }, (_, j) => { const t = (turn * 2 * Math.PI * j) / n; return add(ring.c, add(mul(ring.e1, ring.r * Math.cos(t)), mul(ring.e2, ring.r * Math.sin(t)))); }));
    target.vertices = [...world.flat(), rings[0]!.c, rings.at(-1)!.c].map((q) => toLocal(frame, q).map(r5));
    if (polyhedronFault(target.vertices, target.triangles) === null) return;
  }
  check(target);
};
let lowered = 0, strokes = 0, sprays = 0, limbs = 0;
{
  const d = 100;
  const frames = worldOf(asset, d).frames as Record<string, Frame>;
  const geometry100 = asset.representations[String(d)].geometry as Record<string, Json[]>;
  const flat: Record<string, (q: V3) => [number, number]> = { plan: (q) => [q[0], q[2]], front: (q) => [q[2], q[1]] };
  for (const side of SIDES) {
    const A = frames[`pl-${side}`]!;
    const axis = find(d, "body", `pl-${side}-axis`);
    const before = lineOf(d, "body", axis.id).map((ring) => ring.c);
    retube(axis, A, lineOf(50, "body", axis.id));
    retube(find(d, "structure", `member-pl-${side}-axis`), A, lineOf(50, "structure", `member-pl-${side}-axis`));
    const after = lineOf(d, "body", axis.id).map((ring) => ring.c);
    lowered = Math.max(lowered, ...before.map((q) => nearestOnLine(after, q).gap));
    const traced: { id: string; from: V3[]; to: V3[] }[] = [{ id: axis.id, from: before, to: after }];
    const twigs = (asset.volumes[String(d)].body as Json[]).filter((s) => s.bone === `pl-${side}` && s.material === axis.material && s.id !== axis.id);
    for (const twig of twigs) {
      const from = lineOf(d, "body", twig.id).map((ring) => ring.c);
      const foot = nearestOnLine(before, from[0]!).at;
      const move = sub(nearestOnLine(after, foot).at, foot);
      const local: V3 = [dot(move, A.u), dot(move, A.v), dot(move, A.w)];
      twig.vertices = (twig.vertices as V3[]).map((q) => add(q, local).map(r5));
      check(twig);
      traced.push({ id: twig.id, from, to: from.map((q) => add(q, move)) });
    }
    for (const [view, shapes] of Object.entries(geometry100)) {
      shapes.forEach((shape, at) => {
        if (shape.bone !== `pl-${side}` || shape.region !== "limb-bark") return;
        if (shape.kind === "path" && shape.role === "body" && shape.filled !== false) {
          const { kind: _kind, d: _d, ...rest } = shape;
          shapes[at] = { kind: "body", ...rest, of: [axis.id, ...twigs.map((s) => s.id)] };
          return;
        }
        const project = flat[view];
        if (shape.kind !== "path" || shape.filled !== false || project === undefined) return;
        const points = [...(shape.d as string).matchAll(/(-?[\d.]+) (-?[\d.]+)/g)].map((m) => [Number(m[1]), Number(m[2])] as [number, number]);
        let moved = 0;
        const next = points.map((q) => {
          for (const trace of traced) for (let i = 0; i < trace.from.length; i++) { const f = project(trace.from[i]!); if (Math.hypot(f[0] - q[0], f[1] - q[1]) < 2e-3) { moved++; return project(trace.to[i]!); } }
          return q;
        });
        if (moved === 0) return;
        if (!/^M [-\d. L]+$/.test(shape.d)) throw new Error(`${view} ${shape.id} of 1:${d} is no polyline`);
        strokes++;
        shape.d = next.map((q, i) => `${i === 0 ? "M" : "L"} ${Number(q[0].toFixed(4))} ${Number(q[1].toFixed(4))}`).join(" ");
      });
    }
  }
  const regionOf = new Map((asset.volumes[String(d)].thermal as Json[]).filter((t) => t.of !== undefined).map((t) => [t.of as string, t.region as string]));
  for (const view of ["elevation", "front"]) {
    const shapes = geometry100[view]!;
    const seen = new Set<string>();
    geometry100[view] = shapes.flatMap((shape) => {
      const keep = (of: string[]): Json[] => [{ kind: "body", ...Object.fromEntries(["id", "bone", "role", "z", "filled", "tone", "region", "material", "hatch"].filter((k) => shape[k] !== undefined).map((k) => [k, shape[k]])), of }];
      if (shape.role === "body" && shape.filled !== false && shape.kind !== "body" && (asset.volumes[String(d)].body as Json[]).some((b) => b.id === shape.id && b.bone === shape.bone)) { limbs++; return keep([shape.id]); }
      if (shape.role !== "body" || shape.filled === false || !String(shape.region).startsWith("needles-")) return [shape];
      const key = `${shape.bone}|${shape.region}`;
      if (seen.has(key)) return [];
      seen.add(key);
      const of = (asset.volumes[String(d)].body as Json[]).filter((b) => b.bone === shape.bone && regionOf.get(b.id) === shape.region).map((b) => b.id as string);
      if (of.length === 0) throw new Error(`${view} ${shape.id} of 1:${d}: no solid of ${shape.region} on ${shape.bone}`);
      sprays++;
      return keep(of);
    });
  }
  const frames200 = worldOf(asset, 200).frames as Record<string, Frame>;
  for (const side of SIDES) retube(find(200, "structure", `member-pl-${side}-axis`), frames200[`pl-${side}`]!, lineOf(50, "structure", `member-pl-${side}-axis`));
}

const snapped: Record<number, number> = {};
for (const d of [100, 200]) {
  const { worlds, frames: found } = worldOf(asset, d, "structure");
  const frames = found as Record<string, Frame>;
  const like = find(d, "structure", "joint-trunk-3");
  const half = [0, 1, 2].map((k) => Math.max(...(like.vertices as V3[]).map((p) => Math.abs(p[k]!))));
  snapped[d] = 0;
  const joints: Json[] = [];
  for (const side of SIDES) {
    const [axis, limb] = [find(d, "structure", `member-pl-${side}-axis`), find(d, "structure", `member-limb-${side}`)];
    const A = frames[`pl-${side}`]!;
    const [own, carrier] = [worlds.find((w) => w.id === axis.id)!, worlds.find((w) => w.id === limb.id)!];
    const [first, second] = partsOf([own, carrier]);
    if (partGap(first!, second!, 1) <= 0.2 * 0.00015 * d) continue;
    const near = meshGap(own, carrier);
    const c = mul(add(near.a, near.b), 0.5);
    const r = near.gap / 2 + 0.004;
    const thin = 0.6 * 0.00015 * d;
    const e1 = mul(sub(near.b, near.a), 1 / near.gap);
    const seed: V3 = Math.abs(e1[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
    const e2raw = cross(e1, seed);
    const e2 = mul(e2raw, 1 / len(e2raw));
    const e3 = cross(e1, e2);
    const joint = { ...like, id: `joint-pl-${side}`, bone: `pl-${side}`, member: `pl-${side}`, vertices: (like.vertices as V3[]).map((p) => toLocal(A, add(c, add(mul(e1, (p[0] / half[0]!) * r), add(mul(e2, (p[1] / half[1]!) * thin), mul(e3, (p[2] / half[2]!) * thin))))).map(r5)), transform: { translation: [0, 0, 0] } };
    check(joint);
    joints.push(joint);
    snapped[d] = Math.max(snapped[d]!, 2 * r);
  }
  const structure = asset.volumes[String(d)].structure as Json[];
  structure.splice(Math.max(...structure.map((s, i) => (s.part === "joint" ? i : -1))) + 1, 0, ...joints);
}

const v200 = asset.volumes["200"];
const feature200 = 0.03;
const lastLimb = Math.max(...(v200.body as Json[]).map((s, i) => (s.id.startsWith("limb-") ? i : -1)));
const branches = SIDES.map((side) => {
  const s = JSON.parse(JSON.stringify(find(100, "body", `pl-${side}-axis`))) as Json;
  const { n, k } = tube(s);
  for (let i = 0; i < k; i++) {
    const ps = ring(s, i);
    const c = centre(ps);
    const least = Math.min(...ps.map((p) => len(sub(p, c))));
    const grow = least < 0.6 * feature200 ? (0.6 * feature200) / least : 1;
    ps.forEach((p, j) => { s.vertices[i * n + j] = add(c, mul(sub(p, c), grow)).map(r5); });
  }
  check(s);
  return s;
});
v200.body.splice(lastLimb + 1, 0, ...branches);
const lastRef = Math.max(...(v200.thermal as Json[]).map((s, i) => (s.of !== undefined ? i : -1)));
v200.thermal.splice(lastRef + 1, 0, ...SIDES.map((side) => ({ ...(asset.volumes["100"].thermal as Json[]).find((s) => s.of === `pl-${side}-axis`)! })));
const geometry = asset.representations["200"].geometry as Record<string, Json[]>;
const limbLike = Object.values(geometry).flat().find((s) => s.id === "limb-w1")!;
for (const shapes of Object.values(geometry))
  for (const side of SIDES) {
    const own = shapes.filter((s) => s.bone === `pl-${side}`);
    if (own.length === 0) continue;
    const z = r5(Math.min(...own.map((s) => s.z as number)) - 0.0005);
    shapes.splice(shapes.indexOf(own[0]!), 0, { kind: "body", id: `pl-${side}-wood`, bone: `pl-${side}`, role: "body", z, filled: true, tone: limbLike.tone, ...(limbLike.material === undefined ? {} : { material: limbLike.material }), ...(limbLike.region === undefined ? {} : { region: limbLike.region }), of: [`pl-${side}-axis`] });
  }

const frames500 = worldOf(asset, 500, "structure").frames as Record<string, Frame>;
const report: string[] = [];
let widest = 1;
for (const side of SIDES) {
  const [axis, limb] = [find(500, "structure", `member-pl-${side}-axis`), find(500, "structure", `member-limb-${side}`)];
  const [A, L] = [frames500[`pl-${side}`]!, frames500[`limb-${side}`]!];
  const { n, k } = tube(limb);
  const rings = Array.from({ length: k }, (_, i) => ring(limb, i));
  const line = rings.map((r) => toWorld(L, centre(r)));
  const cut = nearestOnLine(line, A.o);
  if (cut.i === k - 2 && cut.t > 0.97) throw new Error(`limb ${side} of 1:500 does not run past the joint of its plate`);
  const joint = rings[cut.i]!.map((p, j) => add(p, mul(sub(rings[cut.i + 1]![j]!, p), cut.t)));
  const inner = cut.t < 0.03 ? rings.slice(0, cut.i + 1) : [...rings.slice(0, cut.i + 1), joint];
  const outer = [cut.t < 0.03 ? rings[cut.i]! : joint, ...rings.slice(cut.i + 1)];
  if (inner.length < 2) throw new Error(`limb ${side} of 1:500 has no part before the joint of its plate`);
  const [innerTris, outerTris] = [bands(limb, inner.length), bands(limb, outer.length)];
  const outerLocal = outer.map((r) => r.map((p) => toLocal(A, toWorld(L, p))));
  limb.vertices = [...inner.flat(), centre(inner[0]!), centre(inner.at(-1)!)].map((p) => p.map(r5));
  limb.triangles = innerTris;
  axis.triangles = outerTris;
  let wide = 1;
  for (; wide < 2; wide += 0.01) {
    const grown = outerLocal.map((r) => { const c = centre(r); return r.map((p) => add(c, mul(sub(p, c), wide))); });
    axis.vertices = [...grown.flat(), centre(outerLocal[0]!), centre(outerLocal.at(-1)!)].map((p) => p.map(r5));
    if (Math.min(...polyhedronExtents(axis.vertices, axis.triangles[0])) >= 0.0755) break;
  }
  widest = Math.max(widest, wide);
  check(limb); check(axis);
  report.push(`${side}: joint ${(cut.gap * 1000).toFixed(0)} mm from the limb axis, ${inner.length}+${outer.length} rings`);
}
const bole = find(500, "structure", "member-trunk-1");
const foot = Math.min(...(find(500, "body", "trunk-1").vertices as V3[]).map((p) => p[0]!));
const sunk = Math.min(...(bole.vertices as V3[]).map((p) => p[0]!));
bole.vertices = (bole.vertices as V3[]).map((p) => (p[0]! < foot + 0.002 ? [r5(foot + 0.002), p[1]!, p[2]!] : p));
check(bole);

const mm = (x: number): string => (x * 1000).toFixed(0);
const area = { en: "Limb bark: the region states 27.37 m², the bark surface of the limbs, the branches under the plates and their side branches of the 1:50 body (before: an estimate of 18.82 m²).", de: "Astrinde: die Region nennt 27,37 m², die Rindenfläche der Äste, der Zweige unter den Platten und ihrer Seitenzweige des Körpers von 1:50 (zuvor: eine Schätzung von 18,82 m²)." };
for (const d of [50, 100, 200, 500]) asset.volumes[String(d)].decisions.push(area);
asset.volumes["50"].decisions.push({ en: "Structure at 1:50: the joint at the foot of the bole and the mass of the middle bole have the size they have at 1:100, so both lie inside the bole.", de: "Tragwerk in 1:50: das Gelenk am Fuß des Stamms und die Masse des mittleren Stamms haben die Größe, die sie in 1:100 haben, beide liegen damit im Stamm." });
for (const d of [100, 200]) if (snapped[d]! > 0) asset.volumes[String(d)].decisions.push({ en: `Load path at 1:${d}: the member of every branch under a plate ended beside the member of the limb that carries it; a joint, an ellipsoid of at most ${mm(snapped[d]!)} mm along the gap and ${mm(1.2 * 0.00015 * d)} mm across, now stands in the gap between the two, inside the wood where branch and limb grow together.`, de: `Lastpfad in 1:${d}: der Stab jedes Zweigs unter einer Platte endete neben dem Stab des Asts, der ihn trägt; ein Gelenk, ein Ellipsoid von höchstens ${mm(snapped[d]!)} mm längs der Lücke und ${mm(1.2 * 0.00015 * d)} mm quer, steht jetzt in der Lücke zwischen beiden, im Holz, wo Zweig und Ast zusammenwachsen.` });
asset.volumes["100"].decisions.push({ en: `Branches under the plates at 1:100: the six branches that continue the main limbs under their plates lay up to ${mm(lowered)} mm beside the branches of 1:50 and began beside the limb that carries them; they now run on the centre lines of 1:50 with five rings, their side branches moved with them, their members follow the members of 1:50, and the drawing shows the wood of each plate as the projection of these solids; ${strokes} twig strokes of plan and front that begin on a branch begin on it where it runs now. The needle outlines of side and front view enclosed the old course of these branches; the ${sprays} outlines (one per plate and needle region) are now the projection of the needle masses alone, and the ${limbs} outlines of the main limbs (side and front view) are the projection of the limb solids, since a hand-drawn limb left a corner of its solid undrawn.`, de: `Zweige unter den Platten in 1:100: die sechs Zweige, die die Hauptäste unter ihren Platten fortsetzen, lagen bis zu ${mm(lowered)} mm neben den Zweigen von 1:50 und begannen neben dem Ast, der sie trägt; sie laufen jetzt auf den Mittellinien von 1:50 mit fünf Ringen, ihre Seitenzweige sind mitgezogen, ihre Stäbe folgen den Stäben von 1:50, und die Zeichnung zeigt das Holz jeder Platte als Projektion dieser Körper; ${strokes} Zweigstriche in Grundriss und Vorderansicht, die an einem Zweig beginnen, beginnen dort, wo er jetzt verläuft. Die Nadelumrisse von Seiten- und Vorderansicht umschlossen den alten Verlauf dieser Zweige; die ${sprays} Umrisse (einer je Platte und Nadelregion) sind jetzt die Projektion der Nadelmassen allein, und die ${limbs} Umrisse der Hauptäste (Seiten- und Vorderansicht) sind die Projektion der Astkörper, da ein handgezeichneter Ast eine Ecke seines Körpers ungezeichnet liess.` });
asset.volumes["200"].decisions.push({ en: "Members under the plates at 1:200: the member of every branch under a plate follows the member of 1:50 with five rings, as the branch of the body does.", de: "Stäbe unter den Platten in 1:200: der Stab jedes Zweigs unter einer Platte folgt mit fünf Ringen dem Stab von 1:50, wie es der Zweig des Körpers tut." });
asset.volumes["200"].decisions.push({ en: "Branches under the plates at 1:200: the six branches that continue the main limbs under their plates are part of the body as at 1:100, nowhere thinner than 36 mm, so every plate is carried, the members of these branches lie inside the body and the drawing shows each branch as the projection of its solid behind its plate.", de: "Zweige unter den Platten in 1:200: die sechs Zweige, die die Hauptäste unter ihren Platten fortsetzen, gehören wie in 1:100 zum Körper, nirgends dünner als 36 mm, jede Platte ist damit getragen, die Stäbe dieser Zweige liegen im Körper, und die Zeichnung zeigt jeden Zweig als Projektion seines Körpers hinter seiner Platte." });
asset.volumes["500"].decisions.push({ en: `Members at 1:500: the member of every main limb is cut at the joint of its plate, and its outer part, which runs straight to the centre of the plate as the body does, is the member of the plate bone${widest > 1 ? `, its rings up to ${Math.round((widest - 1) * 100)} % wider so that it is nowhere thinner than the smallest feature of 75 mm` : ""}; the member of the lower bole starts where the body starts (before: ${mm(foot - sunk)} mm below it).`, de: `Stäbe in 1:500: der Stab jedes Hauptasts ist am Gelenk seiner Platte geteilt, und sein äußerer Teil, der wie der Körper gerade zur Mitte der Platte läuft, ist der Stab des Plattenknochens${widest > 1 ? `, seine Ringe bis zu ${Math.round((widest - 1) * 100)} % breiter, damit er nirgends dünner ist als das kleinste Merkmal von 75 mm` : ""}; der Stab des unteren Stamms beginnt dort, wo der Körper beginnt (zuvor: ${mm(foot - sunk)} mm darunter).` });
write(process.argv[2]!, doc, indent);
console.log("stone-pine branches moved by at most", mm(lowered), "mm | snapped", JSON.stringify(snapped), "| 1:500", report.join("; "), "| outer members widened", widest.toFixed(2), "| bole foot", foot, "member was", sunk);
