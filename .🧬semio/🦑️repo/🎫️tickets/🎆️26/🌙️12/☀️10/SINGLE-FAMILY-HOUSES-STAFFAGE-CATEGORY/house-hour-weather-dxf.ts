/** 📐 Verify authored house DXF drawings with a separate CAD reader. */
import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { relative, resolve } from "node:path";
import { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { parseArguments, runExport } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🟦️.ts";
import anchors from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/👥️staffage/📍️anchors/🔣️.json";

const base = resolve(import.meta.dir, "🗑️generated/dxf");
const checks = [];
for (const [id, anchor] of Object.entries(anchors)) {
  const { loaded: [house] } = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([id]));
  assert.ok(house, id);
  const floor = house.asset.representations["500"].drawings.find(drawing =>
    drawing.kind === "floor-plan" && drawing.storey === anchor.storey)?.id;
  assert.ok(floor, id);
  for (const [drawing, rain, purpose] of [[floor, "12", "covered person"], ["site-plan", "3", "umbrella"]]) {
    const paths = [];
    for (const hour of ["13", "2"]) {
      const options = parseArguments([
        "--asset", id, "--style", "realistic", "--pose", house.asset.presentation.defaultPose,
        "--scale", "500", "--view", "dark-line", "--drawing", drawing, "--format", "dxf",
        "--out", resolve(base, hour), "--language", "en", "--season-place", "site",
        "--season-date", "2028-07-15", "--season-hour", hour, "--season-rain-mm", rain,
        "--season-wind", "2", "--season-snow", "0",
      ]);
      const [path] = await runExport(options);
      assert.ok(path, id + "/" + drawing + "/" + hour);
      paths.push(relative(base, path));
    }
    checks.push({ id, drawing, purpose, active: paths[0], quiet: paths[1] });
  }
}
await writeFile(resolve(base, "checks.json"), JSON.stringify(checks));
console.log(checks.length * 2, "CAD exports ready for independent reopening");
