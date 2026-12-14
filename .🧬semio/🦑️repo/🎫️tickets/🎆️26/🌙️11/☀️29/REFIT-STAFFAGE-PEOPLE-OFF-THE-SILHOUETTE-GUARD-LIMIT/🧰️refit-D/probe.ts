/** 🧪️ A diagnosis, never a write: `bun probe.ts <file.json> <scale> <solid id>` measures the guard of the file as it is and of a copy in memory whose named solid is not `slender` (the guard then compares its triangles whatever the drawing), to tell a drawing that differs from the solid from a comparison as a stroke. Run it through `run.sh` of lane A.
 * @see ./slender.ts */
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { VIEWPOINTS, measureAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

const [name, scaleArg, id] = process.argv.slice(2) as string[];
const scale = Number(scaleArg);
const show = (label: string, asset: any): void => {
  const m = measureAsset(asset, scale, undefined, undefined, featureOf(scale)) as any;
  console.log(`${label}: ${VIEWPOINTS.map((v) => `${v} ${m.views[v].iou.toFixed(4)}/${(m.views[v].hausdorffM * 1000).toFixed(1)}mm`).join("  ")}`);
};
const asset = readDoc(name!).doc.asset;
show("as it is", asset);
const copy = structuredClone(asset);
delete copy.volumes[scaleArg!].body.find((b: any) => b.id === id).slender;
show(`"${id}" not slender`, copy);
