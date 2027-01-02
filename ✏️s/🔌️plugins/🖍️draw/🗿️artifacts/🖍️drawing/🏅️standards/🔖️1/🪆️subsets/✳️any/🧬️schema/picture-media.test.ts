import { expect, test } from "bun:test";
import Ajv from "ajv";
import drawing from "./🔣️.json";
import mutation from "../../🧱️structure/🧬️schema/🧬️mutations/📥️import-image-asset/🧬️schema/🔣️.json";
import { parseDrawingImageAsset, DrawingAssetsOwner } from "./🟦️.ts";
import { importImageAssetDiff } from "../../🧱️structure/🧬️schema/🧬️mutations/📥️import-image-asset/🦠️mutation/🟦️.ts";
import fixture from "./picture-media.fixture.json";

test("drawing and image mutation schemas agree on stored media", () => {
  const ajv = new Ajv({ strict: false });
  const drawingAsset = ajv.compile(drawing.$defs.DrawingImageAsset);
  const mutationAsset = ajv.compile(mutation.properties.asset);
  for (const row of fixture.cases) {
    const asset = { width: 1, height: 1, mediaType: row.mediaType, source: { kind: "inline", hash: "0".repeat(64), data: "AAAA" } };
    expect(drawingAsset(asset), row.mediaType).toBe(row.valid);
    expect(mutationAsset(asset), row.mediaType).toBe(row.valid);
  }
});

test("asset parsing and mutation enforce the shared MIME cases", () => {
  for (const row of fixture.cases) {
    const asset = { width: 1, height: 1, mediaType: row.mediaType, source: { kind: "inline", hash: "0".repeat(64), data: "AAAA" } };
    const parse = () => parseDrawingImageAsset(asset);
    const mutate = () => importImageAssetDiff({ assets: DrawingAssetsOwner.fromEntriesCold([]), layers: [] }, { assetId: "image", asset: asset as never });
    if (row.valid) { expect(parse().mediaType).toBe(row.mediaType); expect(mutate().entries.image?.mediaType).toBe(row.mediaType); }
    else { expect(parse).toThrow(); expect(mutate).toThrow(); }
  }
});
