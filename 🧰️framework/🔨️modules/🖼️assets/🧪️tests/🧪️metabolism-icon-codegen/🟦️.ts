import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { iconIdToRustVariant, readCatalogSources, renderCatalogArtifacts } from "../../🔣️icons/🏗️builder/📽️projection/🟦️.ts";

test("metabolism stems map to Rust variants", () => {
  expect(iconIdToRustVariant("capsule_J")).toBe("CapsuleJ");
  expect(iconIdToRustVariant("cylindric-tambour_first-storey")).toBe("CylindricTambourFirstStorey");
});

test("the icon catalog comes from the SVG files alone", () => {
  const icons = resolve(import.meta.dir, "../../🔣️icons");
  const pack = JSON.parse(renderCatalogArtifacts("rust").find(({ path }) => path.endsWith("🔤️shortcodes/🔣️.json"))!.content);
  expect(Object.keys(JSON.parse(readFileSync(resolve(icons, "🔣️shortcodes.json"), "utf8")))).toEqual(["emoji"]);
  expect(Object.keys(pack.plain).sort()).toEqual(readCatalogSources(icons).map(({ id }) => id).sort());
});
