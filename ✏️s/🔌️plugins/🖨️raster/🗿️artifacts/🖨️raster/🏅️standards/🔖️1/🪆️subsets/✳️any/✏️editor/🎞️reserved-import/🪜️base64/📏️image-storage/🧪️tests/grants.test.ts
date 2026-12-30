/** 📱️ Checks the shared grant vectors and the small device's notices with exact arithmetic and Node's base64. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import law from "./grants.json";

test("📱️ the limits follow the granted memory", () => {
  for (const row of law.cases) {
    const archive = Math.min(law.formatMaximum, (row.granted ?? law.unknownGrant) / law.bytesPerArchiveByte);
    expect([archive, (archive / 8) * 3]).toEqual([row.archive, row.budget]);
  }
  const stored = Buffer.alloc(law.photoRawBytes).toString("base64").length, small = law.cases[0]!.budget;
  expect([stored <= small, 2 * stored <= small]).toEqual([true, false]);
  const table = readFileSync(resolve(import.meta.dir, "../../../../../🧬️schema/📢️fault-notices/🦀️.rs"), "utf8");
  for (const code of ["raster.image.too-large-small-device", "raster.import.image-too-large-small-device"]) {
    const [, en, de] = new RegExp(`\\("${code}", LocalizedLabel::native\\("([^"]*)", "([^"]*)"\\)\\)`, "u").exec(table)!;
    expect(en).toContain(new Intl.NumberFormat("en-US").format(small));
    expect(de).toContain(new Intl.NumberFormat("de-DE").format(small));
  }
});
