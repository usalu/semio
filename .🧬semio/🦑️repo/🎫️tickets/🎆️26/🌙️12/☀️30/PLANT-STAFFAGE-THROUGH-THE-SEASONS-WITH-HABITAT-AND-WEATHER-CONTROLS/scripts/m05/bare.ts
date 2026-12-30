/** 🪵️ A season file that only strips the foliage of a plant, to look at its wood: `node bare.ts <asset> <out.json>`.
 * @see ../kit/🟦️.ts — the kit */
import { calendar, look, readPlant, writeSeason } from "../kit/🟦️.ts";
const [id, out] = process.argv.slice(2) as [string, string];
const plant = readPlant(id);
const foliage = (plant.asset.thermal.regions as readonly { kind: string; material: string }[]).filter((r) => r.kind === "foliage").map((r) => r.material);
writeSeason(plant, { asset: id, provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "bare", de: "kahl" } }, poses: {}, materials: [], colours: Object.fromEntries(plant.asset.materials.map((m) => [m.id, foliage.includes(m.id) ? "#7a9a50" : "#80786a"])), tissues: [{ id: "foliage", title: { en: "Foliage", de: "Laub" }, materials: foliage, pivot: "centre" }], parts: [], stages: calendar(plant).map((c, i) => ({ stage: c.id, title: c.title, tissues: { foliage: look(i === 0 ? 0 : 1) }, parts: {}, notes: { en: "-", de: "-" } })), weather: {}, swatches: {} } as never, out);
