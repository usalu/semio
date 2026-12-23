// #region 🧲️Header
/** 🔬️ `Paint2dHost` paint witness laws: the `data-layers-json`/`data-assets-json` a raster surface
 * publishes, pinned against the language-neutral fixture and cross-checked against `pngjs`. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { PNG } from "pngjs";
import { describe, expect, it } from "vitest";
import { paint2dAssetExtent, paint2dPaintWitnessDom } from "../../🟦️.tsx";
import contract from "../🧫️fixtures/🔬️paint-witness/🔣️.json";
// #endregion 🔌️Adapters

//#region 🔬️PaintWitness
const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../../..");

describe("paint-2d paint witness", () => {
  /** ⚖️ LAW: every fixture case publishes exactly the declared layer forest and asset extents. */
  it.each(contract.cases)("$name", ({ documentSyncJson, assetsJson, layersJson, assets }) => {
    const witness = paint2dPaintWitnessDom(documentSyncJson, assetsJson);
    expect(witness.layersJson).toBe(layersJson);
    expect(JSON.parse(witness.assetsJson)).toEqual(assets);
    expect(witness.assetsJson.includes("iVBORw0KGgo")).toBe(false);
  });

  /** ⚖️ LAW: the curated raster demo's committed media is published at the extent its record declares, which `pngjs` — a
   * full decoder — confirms. */
  it.each(contract.committedAssets)("reads $path at its real extent", ({ path, mime, width, height }) => {
    const file = readFileSync(resolve(repoRoot, path));
    const decoded = PNG.sync.read(file);
    const published = paint2dPaintWitnessDom("{\"layers\":[]}", JSON.stringify({ media: { mime, width: decoded.width, height: decoded.height, data: file.toString("base64") } })).assetsJson;
    expect(JSON.parse(published).media).toEqual({ mime, width, height, loaded: true });
    expect({ width: decoded.width, height: decoded.height }).toEqual({ width, height });
    expect(published.length).toBeLessThan(128);
  });

  /** ⚖️ LAW: the extent comes from the record alone, so no payload is read and another encoding needs no change here. */
  it("reads nothing from the payload", () => {
    expect(paint2dAssetExtent({ mime: "image/png", data: "iVBORw0KGgoAAAANSUhEUgAAAAIAAAAC" })).toEqual({ mime: "image/png", width: null, height: null, loaded: true });
    expect(paint2dAssetExtent({ mime: "application/x-raw", width: 3, height: 2, data: "%%%" })).toEqual({ mime: "application/x-raw", width: 3, height: 2, loaded: true });
  });
});
//#endregion 🔬️PaintWitness
