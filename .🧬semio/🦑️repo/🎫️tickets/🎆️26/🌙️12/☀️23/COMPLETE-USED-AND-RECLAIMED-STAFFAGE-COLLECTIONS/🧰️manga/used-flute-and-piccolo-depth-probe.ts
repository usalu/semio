/** 🔬️ Prints the plan depths and the paint order of the desk and piccolo shapes of a manga draft in one pose: `bun depth-probe.ts <draft.json> <scale> <pose>`. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
const S = resolve(import.meta.dir, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { evaluate, shapeDepth, restShapeDepth, turnedBone } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { depthOrder } = await load("🔨️modules/🎨️depiction/🧊️depth/🟦️.ts");
const read = (file: string): any => JSON.parse(readFileSync(file, "utf8"));
const asset = read(join(S, "🗂️catalog/🪑️objects/used-flute-and-piccolo/🔣️.json")).asset;
const style = read(join(S, "🗂️catalog/🎭️styles/manga/🔣️.json")).style;
const rendition = read(process.argv[2]!).rendition;
const state = evaluate(asset, { kind: "pose", pose: process.argv[4]! }, { kind: "scale", scale: { denominator: Number(process.argv[3]) } }, { style, rendition });
const items = (state.shapes.plan as any[]).map((e, index) => ({ e, index })).sort((a, b) => a.e.shape.z - b.e.shape.z || a.index - b.index).map(({ e }) => e);
const order = depthOrder(state, "plan", items);
const rank = new Map(order.map((index: number, at: number) => [index, at]));
for (const id of Object.keys(state.bones)) { const f = state.bones[id].frame; const t = (v: any) => [v.x, v.y, v.z]; if (turnedBone(asset, id, { u: t(f.u), v: t(f.v), w: t(f.w) }, "plan")) console.log("turned", id); }
const f = state.bones["picc-body"].frame; console.log("picc-body", JSON.stringify(f));
if (process.argv[5] === "all") items.forEach((item, index) => { const s = item.shape; if (/^(picc-(tube|head-tube|cup-1|bar|head-bar|lid-top)|desk-|upper-tube|flute-lid-top|body-tube)/u.test(s.id)) console.log(s.id.padEnd(18), s.bone.padEnd(11), "authored", String(index).padStart(3), "painted", String(rank.get(index)).padStart(3), "now", shapeDepth(state, s, "plan").toFixed(4), "rest", restShapeDepth(asset, s, "plan", state.representation).toFixed(4)); });
const depth = items.map(({ shape }) => (shape.role === "ground" ? null : { now: shapeDepth(state, shape, "plan"), then: restShapeDepth(asset, shape, "plan", state.representation) }));
const after: number[][] = items.map(() => []);
for (let i = 0; i < items.length; i++)
  for (let j = i + 1; j < items.length; j++) {
    const [a, b] = [depth[i], depth[j]];
    const flip = a !== null && b !== null && items[i].shape.bone !== items[j].shape.bone && a.now - b.now > 0.002 && a.then - b.then <= 0.002;
    after[flip ? j : i]!.push(flip ? i : j);
  }
const reach = items.map((_, from) => { const seen = new Set<number>(); const todo = [...after[from]!]; while (todo.length > 0) { const next = todo.pop()!; if (!seen.has(next)) { seen.add(next); todo.push(...after[next]!); } } return seen; });
const knots = new Map<string, number[]>();
items.forEach((_, a) => { if (!reach[a]!.has(a)) return; const members = items.map((_, b) => b).filter((b) => reach[a]!.has(b) && reach[b]!.has(a)); knots.set(members.join(","), members); });
for (const members of knots.values()) console.log("knot:", members.map((index) => `${index}:${items[index].shape.id}(${items[index].shape.bone} ${depth[index]!.now.toFixed(4)}/${depth[index]!.then.toFixed(4)})`).join(" "));
console.log("knots", knots.size, "painted", [...rank.entries()].filter(([index]) => /^picc-(tube|bar)|^desk-ledge/u.test(items[index].shape.id)).map(([index, at]) => `${items[index].shape.id}@${at}`).join(" "));
