/** ✏️ Shapes the wood of a plant before its season file exists: `node wood.ts <asset> <scale> <out.json> '<habit json>' ['<ends json>'] [hidden-prefix,…]` grows by the habit from the tubed wood and writes a draft season with the part `twigs` for the sketcher. */
import { ends, grow, look, part, readPlant, calendar, twigSolids, writeSeason, type Habit, type Scale } from "../kit/🟦️.ts";
import { tubed } from "./lib.ts";
const [id, scaleText, out, habitText, endsText, hiddenText] = process.argv.slice(2);
const plant = tubed(readPlant(id!));
const scale = Number(scaleText) as Scale;
const hidden = (hiddenText ?? "").split(",").filter((x) => x !== "");
const t0 = performance.now();
const grown = grow(plant, scale, JSON.parse(habitText!) as Habit, { from: (w) => !hidden.some((h) => w.id.startsWith(h)) });
const forks = endsText && endsText !== "-" ? ends(plant, scale, grown, JSON.parse(endsText)) : [];
const bark = plant.asset.thermal.regions.filter((r: any) => r.kind === "bark").map((r: any) => r.material as string);
const foliage = plant.asset.thermal.regions.filter((r: any) => r.kind === "foliage").map((r: any) => r.material as string);
const young = bark.at(-1)!;
const tissues = [{ id: "leaves", title: { en: "Leaves", de: "Laub" }, materials: foliage, pivot: "centre" as const }, ...(hidden.length ? [{ id: "sticks", title: { en: "Sticks", de: "Stecken" }, materials: [young], ids: hidden, pivot: "base" as const }] : [])];
const all = Object.fromEntries(tissues.map((t) => [t.id, look(0)]));
writeSeason(plant, { asset: id!, provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "draft", de: "Entwurf" } } as never, poses: Object.fromEntries(plant.asset.poses.map((p: any) => [p.id, p.title])), materials: [], colours: Object.fromEntries(plant.asset.materials.map((m) => [m.id, bark.includes(m.id) ? "#5b5650" : "#7c9a5a"])), tissues, parts: [part("twigs", { en: "Twigs", de: "Zweige" }, "base", 1, { [scale]: twigSolids(plant, [...grown, ...forks], { material: young, tone: 0.4, prefix: "twig" }) }, { en: "draft", de: "Entwurf" })], stages: calendar(plant).map((c) => ({ stage: c.id, title: c.title, tissues: all, parts: { twigs: look(1) }, notes: { en: "draft", de: "Entwurf" } })), weather: {}, swatches: {} }, out);
const lengths = grown.map((t) => t.lengthM);
console.log("grown", grown.length, "ends", forks.length, "ms", Math.round(performance.now() - t0), "length max/median/min", lengths[0]?.toFixed(2), lengths[lengths.length >> 1]?.toFixed(2), lengths.at(-1)?.toFixed(2), "orders", JSON.stringify(grown.reduce((o, t) => ({ ...o, [t.order]: (o[t.order] ?? 0) + 1 }), {} as Record<number, number>)));
