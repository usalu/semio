/** 🧪️ Probe: which part causes a front-view Hausdorff distance at 1:50: the measure is repeated with groups of parts removed from drawing and volume. bun probe-bisect.ts <asset.json> name=regex,name=regex */
import { measureAsset } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
const text = await Bun.file(process.argv[2]!).text();
const groups: Record<string, RegExp> = Object.fromEntries((process.argv[3] ?? "none=^$").split(",").map((x) => { const [k, v] = x.split("="); return [k!, new RegExp(v!)]; }));
for (const [name, re] of Object.entries(groups)) {
  const a = JSON.parse(text).asset;
  for (const v of ["elevation", "front", "plan"]) a.representations["50"].geometry[v] = a.representations["50"].geometry[v].filter((s: any) => !re.test(s.id));
  a.volumes["50"].body = a.volumes["50"].body.filter((s: any) => !re.test(s.id));
  const m: any = measureAsset(a, 50, undefined, undefined, 0.0075);
  console.log(name.padEnd(8), "front", m.views.front.hausdorffM.toFixed(4), m.views.front.iou.toFixed(3), "plan", m.views.plan.hausdorffM.toFixed(4));
}
