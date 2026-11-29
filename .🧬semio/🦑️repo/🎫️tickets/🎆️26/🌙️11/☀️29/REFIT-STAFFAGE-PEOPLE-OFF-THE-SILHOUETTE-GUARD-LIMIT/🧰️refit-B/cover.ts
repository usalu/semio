/** 🧮️ Which body solids a drawn shape stands for in one view of the default pose: cover.ts <id|file.json> <scale>:<view>:<shape id>… prints per shape the solids whose projected vertices lie to at least 70 % inside it and that no filled shape of their own id draws in that view (with kind and bone; after `partly` the solids it holds to 30 to 70 %, marked `orphan` when no other filled shape holds them to 70 %), and for `<scale>:<view>:+<solid id>` the share of the solid inside the filled shapes that hold most of it. */
import { join } from "node:path";
import { inside, scene } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️silhouette/R4-P/lib.ts";
import { S, readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

const { project } = await import(join(S, "🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts"));
const [name, ...specs] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const scenes = new Map<string, any>();
for (const spec of specs) {
  const [scale, view, what] = spec.split(":") as [string, string, string];
  const key = `${scale} ${view}`;
  if (!scenes.has(key)) {
    const sc = scene(asset, Number(scale), view);
    const points = new Map<string, { x: number; y: number }[]>();
    for (const w of sc.solids as any[]) { const list = points.get(w.id) ?? []; for (let i = 0; i < w.positions.length; i += 3) list.push(project(view as never, w.positions[i], w.positions[i + 1], w.positions[i + 2])); points.set(w.id, list); }
    scenes.set(key, { sc, points, filled: (sc.evaluated as any[]).filter((s) => s.closed && s.shape.filled !== false) });
  }
  const { points, filled } = scenes.get(key);
  const body = new Map<string, any>((asset.volumes[scale].body as any[]).map((b) => [b.id, b]));
  const share = (id: string, rings: any): number => { const list = points.get(id)!; return list.filter((p: any) => rings.some((ring: any) => inside(p, [ring]))).length / list.length; };
  if (what.startsWith("+")) {
    const id = what.slice(1);
    if (!points.has(id)) { console.log(`${key} +${id}: no such solid`); continue; }
    const by = filled.map((s: any) => ({ id: s.shape.id, part: share(id, s.rings) })).filter((x: any) => x.part > 0.05).sort((a: any, b: any) => b.part - a.part).slice(0, 4);
    console.log(`${key} +${id} (${body.get(id)?.kind}@${body.get(id)?.bone}): ${by.map((x: any) => `${x.id} ${(x.part * 100).toFixed(0)}%`).join(", ") || "inside no filled shape"}`);
    continue;
  }
  const mine = filled.filter((s: any) => s.shape.id === what);
  if (mine.length === 0) { console.log(`${key} ${what}: no filled shape`); continue; }
  const rings = mine.flatMap((s: any) => s.rings);
  const own = new Set(filled.map((s: any) => s.shape.id));
  const held = [...points.keys()].map((id) => ({ id, part: share(id, rings) })).filter((x) => x.part >= 0.7 && (x.id === what || !own.has(x.id)));
  const elsewhere = (id: string): number => Math.max(0, ...filled.filter((s: any) => s.shape.id !== what).map((s: any) => share(id, s.rings)));
  const partly = [...points.keys()].map((id) => ({ id, part: share(id, rings) })).filter((x) => x.part >= 0.3 && x.part < 0.7 && !own.has(x.id)).map((x) => ({ ...x, orphan: elsewhere(x.id) < 0.7 }));
  console.log(`${key} ${what}@${mine[0].shape.bone} ${mine[0].shape.kind}${mine[0].shape.solid ? `/${mine[0].shape.solid.kind}${mine[0].shape.solid.sweep ?? ""}` : ""}: ${held.map((x) => `${x.id}(${body.get(x.id)?.kind}@${body.get(x.id)?.bone})`).join("+") || "holds no solid"}${partly.length ? ` | partly ${partly.map((x) => `${x.orphan ? "orphan " : ""}${x.id} ${(x.part * 100).toFixed(0)}%`).join(", ")}` : ""}`);
}
