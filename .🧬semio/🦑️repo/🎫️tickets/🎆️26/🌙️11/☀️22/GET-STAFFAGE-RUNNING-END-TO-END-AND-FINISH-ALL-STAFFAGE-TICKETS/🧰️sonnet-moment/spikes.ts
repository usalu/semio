/** 🔬️ Scans one clip finely: shortfall with and without inertia, and the largest segment acceleration: `spikes.ts --asset id --clip id --from 0 --to 0.2 --step 0.0005`. */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
const S = "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules";
const { momentBalanceOf } = await import(`${S}/🗂️catalog/🩺️check/⚖️moment/🟦️.ts`);
const { evaluate } = await import(`${S}/🧮️evaluation/🟦️.ts`);
const { solveStructure } = await import(`${S}/🏗️structure/🟦️.ts`);
const { assetPathsFromFiles, DEFAULT_CATALOG_ROOT } = await import(`${S}/🗂️catalog/📥️files/🟦️.ts`);
const { values } = parseArgs({ options: { asset: { type: "string" }, clip: { type: "string" }, from: { type: "string" }, to: { type: "string" }, step: { type: "string" } } });
const entry = (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((c: { folder: string }) => c.folder === values.asset)!;
const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
for (let t = Number(values.from); t <= Number(values.to) + 1e-9; t += Number(values.step)) {
  const physical = evaluate(asset, { kind: "clip", clip: values.clip, timeS: t });
  const structure = solveStructure(physical);
  const dynamic = momentBalanceOf(asset, t, physical, structure), still = momentBalanceOf(asset, t, physical, { ...structure, inertialForces: [] });
  const peak = Math.max(0, ...Object.values(physical.kinematics.segmentAccelerations).map((a: any) => Math.hypot(a.x, a.y, a.z)));
  console.log(`${t.toFixed(4)} dyn ${dynamic ? dynamic.normNm.toFixed(1) : "-"} ${dynamic?.cause ?? ""} still ${still ? still.normNm.toFixed(1) : "-"} ${still?.cause ?? ""} peakAcc ${peak.toFixed(1)} contacts ${physical.contacts.join(",")}`);
}
