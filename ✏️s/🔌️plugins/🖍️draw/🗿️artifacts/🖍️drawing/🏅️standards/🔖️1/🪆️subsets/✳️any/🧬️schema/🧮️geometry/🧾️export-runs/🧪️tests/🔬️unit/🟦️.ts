/** 🧪️ Export plans, pixel limits and progress texts against the shared cases, derived independently from the encoder bounds. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import { checkSizes, exportRuns, planExport, chooseExportSetting, exportSettings, effectsFit, largestEffectScale, largestFittingScale, rasterFits, runPreview, runScale, type ExportRequest } from "../../🟦️";

describe("export runs", () => {
  test("plans and refusals", () => {
    for (const row of fixture.plans as { request: ExportRequest; scales?: number[]; runs?: number; single?: number; refusal?: string }[]) {
      const planned = planExport(row.request);
      if (row.refusal) expect(planned).toEqual({ refusal: row.refusal });
      else {
        expect(planned).toEqual({ plan: { scales: row.scales!, single: row.single ?? null } });
        if ("plan" in planned) expect([exportRuns(planned.plan), runScale(planned.plan, row.runs!)]).toEqual([row.runs!, null]);
      }
    }
  });
  test("pixel limits and sizes", () => {
    for (const row of fixture.fits) expect(rasterFits(row.format, row.width, row.height)).toBe(row.fits);
    for (const row of fixture.sizes as { request: ExportRequest; world: [number, number]; refusal: string | null }[]) {
      const planned = planExport(row.request);
      if (!("plan" in planned)) throw Error(planned.refusal);
      expect(checkSizes(row.request, planned.plan, row.world)).toBe(row.refusal);
    }
  });
  test("the largest scale that fits", () => {
    for (const row of fixture.largest) expect(largestFittingScale(row.format, row.world as [number, number])).toBe(row.scale);
  });
  test("effects painted in one piece", () => {
    for (const row of fixture.effects) {
      expect(effectsFit(row.width, row.height, row.spread)).toBe(row.fits);
      expect(largestEffectScale(row.width, row.height, row.scale, row.spread, row.depth)).toBe(row.largest);
    }
  });
  test("panel settings", () => {
    for (const row of fixture.settings) expect<unknown>(exportSettings(row.ids)).toEqual(row.expected);
    for (const row of fixture.choices) expect<unknown>(chooseExportSetting(row.settings, row.name, row.value)).toEqual(row.next);
  });
  test("progress texts", () => {
    for (const row of fixture.previews) expect(runPreview(row.run, row.runs)).toBe(row.text);
    expect(JSON.parse(runPreview(1, 3))).toEqual({ en: "Export 2 of 3", de: "Export 2 von 3" });
  });
});
