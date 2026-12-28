/** 🧪️ Picture assets under undo against the shared cases, on the TypeScript twins of the two asset mutations. */
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { DrawingAssetsOwner } from "../../../🟦️.ts";
import { foldImageAssetDelta, importImageAssetDiff, type AssetDocument } from "../../../../../🧱️structure/🧬️schema/🧬️mutations/📥️import-image-asset/🦠️mutation/🟦️.ts";
import { removeImageAssetDiff } from "../../../../../🧱️structure/🧬️schema/🧬️mutations/🗑️remove-image-asset/🦠️mutation/🟦️.ts";
import law from "./🧫️fixtures/🔣️.json";

type Row = { mutation: string; asset?: string; layer?: string; picture?: string };
type Layer = { kind: "image"; id: string; imageKey: string };
const edits = law.edits as unknown as Record<string, Row[]>;
const picture = (name: string) => ({ width: 1, height: 1, mediaType: "image/png" as const, source: { kind: "inline" as const, hash: createHash("sha256").update(name).digest("hex"), data: Buffer.from(name.padEnd(3)).toString("base64") } });
const empty = (): AssetDocument => ({ assets: DrawingAssetsOwner.fromEntriesCold([]), layers: [] });
const layersOf = (document: AssetDocument) => document.layers as unknown as Layer[];
const names = (document: AssetDocument) => [...DrawingAssetsOwner.entries(document.assets)].map(([id]) => id).sort();
const state = (document: AssetDocument) => ({ assets: names(document), layers: layersOf(document).map(layer => [layer.id, layer.imageKey]) });
const add = (document: AssetDocument, name: string) => foldImageAssetDelta(document, importImageAssetDiff(document, { assetId: name, asset: picture(name) }));
const remove = (document: AssetDocument, name: string) => foldImageAssetDelta(document, removeImageAssetDiff(document, { assetId: name }));
const show = (document: AssetDocument, layers: Layer[]) => ({ ...document, layers: layers as unknown as AssetDocument["layers"] });

test("withdrawing an edit keeps every picture another edit shows", () => {
  for (const row of law.replay) {
    let document = empty();
    const refused: string[] = [];
    for (const name of row.log.filter(name => !(row.reverted as string[]).includes(name))) {
      edits[name]!.forEach((mutation, at) => {
        if (mutation.mutation === "importImageAsset") document = add(document, mutation.asset!);
        else if (mutation.mutation === "createLayer" && names(document).includes(mutation.picture!)) document = show(document, [...layersOf(document), { kind: "image", id: mutation.layer!, imageKey: mutation.picture! }]);
        else if (mutation.mutation === "updateImage" && layersOf(document).some(layer => layer.id === mutation.layer)) document = show(document, layersOf(document).map(layer => layer.id === mutation.layer ? { ...layer, imageKey: mutation.picture! } : layer));
        else refused.push(`${name}#${at}`);
      });
    }
    expect({ ...state(document), refused }).toEqual(row.expect as never);
  }
});

test("removing an image asset is removing it if unused", () => {
  for (const row of law.remove) {
    let document = empty();
    for (const name of row.assets) document = add(document, name);
    document = show(document, (row.layers as [string, string][]).map(([id, imageKey]) => ({ kind: "image", id, imageKey })));
    expect(names(remove(document, row.remove))).toEqual(row.expect.assets);
  }
});
