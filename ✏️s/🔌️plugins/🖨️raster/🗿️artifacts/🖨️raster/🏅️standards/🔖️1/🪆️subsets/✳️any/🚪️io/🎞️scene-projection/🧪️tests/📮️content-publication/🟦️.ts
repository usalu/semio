/** 📮️ Images by content, the TypeScript twin of `🔬️unit/🦀️.rs`: the shared edit sequence replayed over PNGs pngjs writes, referenced
 * with the window-resource hash the host verifies pages with. Oracles: Ajv judges every lane entry, pngjs reads each arrived
 * image back to its pixels, lodash derives the images a publication pushes, keeps the bounded memory of the published ones and orders hidden layers last. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import difference from "lodash/difference.js";
import sortBy from "lodash/sortBy.js";
import takeRight from "lodash/takeRight.js";
import { PNG } from "pngjs";
import { windowResourceTextDigest } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🟦️.ts";
import fixture from "../🧫️fixtures/📮️content-publication/🔣️.json";

type Image = keyof typeof fixture.images;
const reference = (text: string) => `${windowResourceTextDigest([text])}.${new TextEncoder().encode(text).length}`;
const encoded = new Map((Object.keys(fixture.images) as Image[]).map((name) => {
  const { width, height, rgba } = fixture.images[name];
  const png = new PNG({ width, height });
  png.data.set(Array.from({ length: width * height }, () => rgba).flat());
  return [name, JSON.stringify(PNG.sync.write(png).toString("base64"))] as const;
}));

function remember(published: readonly string[], shown: readonly string[], capacity: number) {
  return { fresh: difference(shown, published), published: takeRight([...difference(published, shown), ...shown], Math.max(capacity, shown.length)) };
}

describe("raster images by content", () => {
  const entrySchema = new Ajv({ strict: false }).compile(fixture.entry);
  const held = new Map<string, string>();
  let published: string[] = [];
  const references = new Map<Image, string>();

  for (const step of fixture.steps) {
    test(step.name, () => {
      const assets = Object.entries(step.assets) as [string, Image][];
      const lane = Object.fromEntries(assets.map(([asset, image]) => [asset, { digest: image, mime: "image/png", width: fixture.images[image].width, height: fixture.images[image].height, content: reference(encoded.get(image)!) }]));
      for (const [asset, image] of assets) {
        expect(entrySchema(lane[asset])).toBe(true);
        expect(lane[asset]!.content).toBe(references.get(image) ?? lane[asset]!.content);
        references.set(image, lane[asset]!.content);
      }
      const { fresh, published: next } = remember(published, assets.map(([, image]) => image), fixture.remembered);
      expect(assets.filter(([, image]) => fresh.includes(image)).map(([asset]) => asset)).toEqual(step.pushed);
      for (const image of fresh) held.set(image, encoded.get(image)!);
      for (const [asset, image] of assets) {
        const arrived = PNG.sync.read(Buffer.from(JSON.parse(held.get(image)!) as string, "base64"));
        expect([arrived.width, arrived.height, Array.from(arrived.data.subarray(0, 4))]).toEqual([lane[asset]!.width, lane[asset]!.height, fixture.images[image].rgba]);
      }
      published = next;
    });
  }

  test("the published memory is bounded", () => {
    let held: string[] = [];
    const sent = fixture.memory.publications.map((shown) => {
      const next = remember(held, shown, fixture.memory.capacity);
      held = next.published;
      return next.fresh;
    });
    expect(sent).toEqual(fixture.memory.fresh);
  });

  test("hidden layers are pushed last", () => {
    const { assets, hidden, order } = fixture.hiddenLast;
    expect(sortBy(Object.keys(assets), (asset) => hidden.includes(asset))).toEqual(order);
  });
});
