/** 🧪️ Probe: the silhouette agreement of the default pose (IoU, Hausdorff and where the worst point lies) per view at a scale. bun probe-silhouette.ts <asset.json> <scale> */
import { measureAsset } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { featureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
const a = (await Bun.file(process.argv[2]!).json()).asset, sc = Number(process.argv[3] ?? 50);
const m: any = measureAsset(a, sc, undefined, undefined, featureOf(sc));
for (const v of ["elevation", "front", "plan"]) { const x = m.views[v]; console.log(v, Object.fromEntries(Object.entries(x).filter(([, val]) => typeof val !== "object" || (Array.isArray(val) && val.length < 8) || (val && Object.keys(val).length < 8)))); }
