/** 🧲️ Which drawn shapes make the group tier of the matrix report a bone: `bun drift.ts <id|file.json> [--scales 50,100]` evaluates every subject of the matrix (poses, clip instants, transitions) and, per scale, bone and pair of views whose union extents differ by more than the tolerance in some subject, prints the worst subject, the two unions and the shapes that reach beyond the union of the other view there (id, kind, the kind of its sweep, by how many millimetres), then every shape of the bone per view. Run it from `T` (the multiview suite).
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🔭️multiview-coverage/⚓️landmarks.ts — the tier it explains */
import { join } from "node:path";
import { S, readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

const T = join(S, "🧪️tests", "🧰️support", "🔭️multiview-coverage");
const args = process.argv.slice(2);
const scalesArg = args.includes("--scales") ? args[args.indexOf("--scales") + 1]!.split(",") : undefined;
const engine = await import(join(T, "🟦️.ts"));
const { evaluate } = await import(join(S, "🔨️modules", "🧮️evaluation", "🟦️.ts"));
const AXES = [["height", "elevation", "y", "front", "y"], ["forward", "elevation", "x", "plan", "x"], ["lateral", "front", "x", "plan", "y"]] as const;
type Range = [number, number];
const rangeOf = (rings: any[], axis: "x" | "y"): Range | undefined => {
  const values = rings.flat().map((p: any) => p[axis] as number);
  return values.length === 0 ? undefined : [Math.min(...values), Math.max(...values)];
};
const asset = readDoc(args[0]!).doc.asset;
const tolerance = engine.toleranceM(asset) as number;
const label = (s: any): string => `${s.id}(${s.kind}${s.solid ? `/${s.solid.kind}${s.solid.sweep ?? ""}` : ""}${s.filled ? "" : " stroke"})`;
let total = 0;
for (const key of Object.keys(asset.representations).filter((k) => engine.authoredOf(asset, k) !== undefined && (scalesArg === undefined || scalesArg.includes(k)))) {
  const worst = new Map<string, { mm: number; n: number; subject: string; text: string }>();
  for (const subject of engine.subjects(asset, Number(key))) {
    let state: any;
    try { state = evaluate(asset, subject.query, engine.scaleSelector(Number(key))); } catch { continue; }
    for (const [name, a, aAxis, b, bAxis] of AXES) {
      const bones = new Set<string>(state.shapes[a].filter((e: any) => e.shape.role !== "ground").map((e: any) => e.shape.bone as string));
      for (const bone of bones) {
        const left = state.shapes[a].filter((e: any) => e.shape.bone === bone && e.shape.role !== "ground").map((e: any) => ({ e, r: rangeOf(e.rings, aAxis) })).filter((x: any) => x.r !== undefined);
        const right = state.shapes[b].filter((e: any) => e.shape.bone === bone && e.shape.role !== "ground").map((e: any) => ({ e, r: rangeOf(e.rings, bAxis) })).filter((x: any) => x.r !== undefined);
        if (left.length === 0 || right.length === 0) continue;
        const union = (list: any[]): Range => [Math.min(...list.map((x) => x.r[0])), Math.max(...list.map((x) => x.r[1]))];
        const [ua, ub] = [union(left), union(right)];
        const delta = Math.max(Math.abs(ua[0] - ub[0]), Math.abs(ua[1] - ub[1]));
        if (!(delta > tolerance)) continue;
        if (left.length === 1 && right.length === 1 && left[0].e.shape.id === right[0].e.shape.id) continue;
        const k = `${bone} ${name}`;
        const known = worst.get(k) ?? { mm: -1, n: 0, subject: "", text: "" };
        known.n++;
        if (delta > known.mm) {
          const beyond = (list: any[], other: Range): string => list.map((x) => ({ x, over: Math.max(other[0] - x.r[0], x.r[1] - other[1]) })).filter((y) => y.over > tolerance / 4).sort((p, q) => q.over - p.over).map((y) => `${label(y.x.e.shape)} +${(y.over * 1000).toFixed(0)}`).join(", ") || "-";
          Object.assign(known, { mm: delta, subject: subject.id, text: `${a} [${ua[0].toFixed(3)}, ${ua[1].toFixed(3)}] vs ${b} [${ub[0].toFixed(3)}, ${ub[1].toFixed(3)}]\n      beyond in ${a}: ${beyond(left, ub)}\n      beyond in ${b}: ${beyond(right, ua)}\n      ${a}: ${left.map((x: any) => label(x.e.shape)).join(" ")}\n      ${b}: ${right.map((x: any) => label(x.e.shape)).join(" ")}` });
        }
        worst.set(k, known);
      }
    }
  }
  for (const [k, v] of [...worst].sort()) console.log(`${asset.id} 1:${key} ${k} ×${v.n} worst ${(v.mm * 1000).toFixed(0)} mm @ ${v.subject}: ${v.text}`);
  total += worst.size;
  console.log(`${asset.id} 1:${key}: ${worst.size} drifting bone pairs, tolerance ${(tolerance * 1000).toFixed(1)} mm`);
}
console.log(`drifting bone pairs: ${total}`);
