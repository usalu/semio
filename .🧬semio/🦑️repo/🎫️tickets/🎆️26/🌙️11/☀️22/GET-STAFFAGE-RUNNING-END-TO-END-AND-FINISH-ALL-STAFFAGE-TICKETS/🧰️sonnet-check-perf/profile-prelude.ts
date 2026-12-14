import { readFileSync } from "node:fs";
const R = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { SCALE_DENOMINATORS } = await import(`${R}/🧬️schema/🟦️.ts`);
const { validateAsset } = await import(`${R}/🔨️modules/🗂️catalog/🟦️.ts`);
const { measureSuitability, DEFAULT_PRINT_PROFILE } = await import(`${R}/🔨️modules/🖨️representation/🟦️.ts`);
const { drawingsOf, planOf } = await import(`${R}/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts`);
const { defaultDepictionOptions, depictDrawing } = await import(`${R}/🔨️modules/🎨️depiction/🟦️.ts`);
const asset = JSON.parse(readFileSync(process.argv[2]!, "utf8")).asset;
const unchecked = { id: "unchecked", title: { en: "", de: "" }, description: { en: "", de: "" }, minStrokeMm: 0, minGapMm: 0, minFeatureMm: 0, minHatchSpacingMm: 0, source: "illustrative" } as any;
const acc: Record<string, { ms: number; n: number }> = {};
const time = <T,>(k: string, f: () => T): T => { const t = performance.now(); const r = f(); const e = (acc[k] ??= { ms: 0, n: 0 }); e.ms += performance.now() - t; e.n++; return r; };
time("validateAsset", () => validateAsset(asset, {}));
for (const d of SCALE_DENOMINATORS) {
  const rep = asset.representations[`${d}`];
  if (!rep || rep.status === "unavailable") continue;
  time("measureSuitability(asset)", () => measureSuitability(asset, rep, d, DEFAULT_PRINT_PROFILE));
  for (const drawing of drawingsOf(rep)) {
    const plan = time("planOf", () => planOf(asset, d, drawing.id));
    time("measureSuitability(drawing)", () => measureSuitability(plan.asset, plan.asset.representations[`${d}`], d, DEFAULT_PRINT_PROFILE));
    for (const view of ["dark-line", "light-solid"] as const) time("depictDrawing", () => depictDrawing(asset, d, drawing.id, { ...defaultDepictionOptions("realistic", view, "en", d), profile: unchecked }));
  }
}
for (const [k, v] of Object.entries(acc)) console.log(k.padEnd(30), (v.ms / 1000).toFixed(1) + " s", v.n, "calls");
