/** 🔬️ Measures the agreement of the drawn cut with the volume cut for the sections of one house candidate: `bun cut-probe.ts <asset document json> [drawing ids, comma separated]`. */
import { readFileSync } from "node:fs";
import { measureCutAgreement } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/📏️agreement/🟦️.ts";

const asset = JSON.parse(readFileSync(process.argv[2]!, "utf8")).asset;
const ids = (process.argv[3] ?? "section-a,section-b").split(",");
for (const scale of [50, 100, 200, 500])
  for (const id of ids) {
    const m = measureCutAgreement(asset, scale, id);
    console.log(`1:${scale} ${id} plane ${m.plane} drawnCuts ${m.drawnCuts} volumeLoops ${m.volumeLoops} outsideMm ${m.outsideMm.toFixed(3)} uncoveredMm ${m.uncoveredMm.toFixed(3)} agrees ${m.agrees}`);
  }
