/** 🖊️ Drawn marks of a plant: `node marks.ts <asset>` prints per representation and viewpoint the shape id stems with their material, region and count. */
import { readPlant } from "../kit/🟦️.ts";
const plant = readPlant(process.argv[2]!);
for (const [name, representation] of Object.entries(plant.asset.representations) as [string, { geometry?: Record<string, readonly { id: string; material?: string; region?: string; fill?: unknown }[]> }][])
  for (const [view, shapes] of Object.entries(representation.geometry ?? {})) {
    const by: Record<string, number> = {};
    for (const s of shapes) { const k = `${s.id.replace(/[-0-9]+$/u, "")}|${s.material ?? ""}|${s.region ?? ""}`; by[k] = (by[k] ?? 0) + 1; }
    console.log(name, view, JSON.stringify(by).slice(0, 1500));
  }
