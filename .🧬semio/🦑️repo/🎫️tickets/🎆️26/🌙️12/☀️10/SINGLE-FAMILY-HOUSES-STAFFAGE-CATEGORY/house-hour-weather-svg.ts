/** 🖋️ Check the named architectural SVG exports against the selected local hour and weather. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { XMLParser, XMLValidator } from "fast-xml-parser";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { parseArguments, runExport } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🟦️.ts";
import anchors from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/👥️staffage/📍️anchors/🔣️.json";

const parser = new XMLParser({ ignoreAttributes: false });
const base = resolve(import.meta.dir, "🗑️generated/svg");
for (const [id, anchor] of Object.entries(anchors)) {
  const { loaded: [house] } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([id]));
  assert.ok(house, id);
  const plans = house.asset.representations["500"].drawings;
  const floor = plans.find(drawing => drawing.kind === "floor-plan" && drawing.storey === anchor.storey)?.id;
  assert.ok(floor, id);
  const cases = [
    { drawing: floor, rain: "12", hour: "13", mark: "visitor-indoor", lang: "en" },
    { drawing: floor, rain: "0", hour: "2", mark: null, lang: "de" },
    { drawing: "site-plan", rain: "3", hour: "13", mark: "visitor-rain", lang: "en" },
  ] as const;
  for (const { drawing, rain, hour, mark, lang } of cases) {
    const options = parseArguments([
      "--asset", id, "--style", "realistic", "--pose", house.asset.presentation.defaultPose,
      "--scale", "500", "--view", "dark-line", "--drawing", drawing, "--format", "svg", "--out", base,
      "--language", lang, "--season-place", "site", "--season-date", "2028-07-15", "--season-hour", hour,
      "--season-rain-mm", rain, "--season-wind", "2", "--season-snow", "0",
    ]);
    const paths = await runExport(options);
    assert.equal(paths.length, 1, id);
    const svg = await readFile(paths[0], "utf8");
    assert.equal(XMLValidator.validate(svg), true, id);
    assert.ok(parser.parse(svg).svg, id);
    const staffage = [...svg.matchAll(/\bid="([^"]*visitor-[^"]+)"/g)].map(([, value]) => value);
    assert.equal(staffage.length > 0, Boolean(mark), id + "/" + drawing + "/" + hour + ": " + staffage.join(" "));
    if (mark) assert.ok(staffage.every(value => value.includes(mark)), id + "/" + drawing);
  }
  console.log(id, "covered floor, midnight floor and rain site SVG verified");
}
