/** 🧪️ The React content store asks for the same pictures the fixture names, lodash derives each step's uploads, releases and
 * missing pictures from its rows, and Sharp decodes every recorded PNG to its colour. */
import { expect, test } from "bun:test";
import _ from "lodash";
import sharp from "sharp";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { SceneContentStore } from "../../../../🗣️Interpreter/🚚️surface-scene-lanes/🧊️content/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type ImageName = keyof typeof fixture.images;

const content = (image: ImageName) => JSON.stringify(fixture.images[image].data);
const reference = (image: ImageName) => `${windowResourceTextDigest([content(image)])}.${Buffer.byteLength(content(image))}`;
const imageOf = (key: string) => (Object.keys(fixture.images) as ImageName[]).find((image) => key.endsWith(reference(image)))!;

test("a surface asks only for missing pictures and keeps or replaces each one", () => {
  const store = new SceneContentStore("paint2d-image-content", "composite");
  const ledger: Record<string, string> = {};
  let layers: Record<string, string | null> = {};
  const known: string[] = [];
  let flat: string[] = [];
  let shown: Record<string, string> = {};
  for (const step of fixture.steps) {
    const assets = step.assets as Record<string, ImageName | null>;
    const next = step.layers as Record<string, string | null>;
    const named = _.compact(_.values(next));
    const references = _.uniq(_.compact(_.values(assets)).map(reference));
    store.want(references, step);
    store.retain(known);
    for (const [id, key] of _.toPairs(layers)) {
      const renamed = next[id];
      if (key && renamed && renamed !== key && !(renamed in ledger) && key in ledger) ledger[renamed] = ledger[key]!;
    }
    for (const [key, image] of _.toPairs(assets)) if (image && _.includes(_.values(ledger), image)) ledger[key] = image;
    const releases = _.union(_.keys(ledger), flat).filter((key) => !(key in assets) && !named.includes(key));
    for (const key of releases) delete ledger[key];
    expect(_.sortBy(releases), step.name).toEqual(step.releases);
    const first = _.compact(_.map(_.toPairs(next), ([id, key]) => (shown[id] === "" && key && !(key in ledger) ? key : null)));
    flat = _.difference(named.filter((key) => !(key in ledger)), first);
    expect(_.sortBy(flat), step.name).toEqual(step.placeholders);
    const asks = () => store.batch().map((request) => imageOf(request.key));
    expect(_.sortBy(asks()), step.name).toEqual(step.requests);
    if (step.gone) {
      store.accept(store.batch().map((request) => `${request.key} gone\n`).join(""));
      expect(asks(), step.name).toEqual([]);
      store.want(references, {});
      expect(_.sortBy(asks()), step.name).toEqual(step.requests);
    }
    store.accept(store.batch().map((request) => `${request.key}.${request.page} ${Buffer.byteLength(content(imageOf(request.key)))}\n${content(imageOf(request.key))}`).join(""));
    expect(store.holds(references), step.name).toBe(true);
    known.push(...references);
    const uploads = _.keys(_.pickBy(assets, (image, key) => image !== null && ledger[key] !== image));
    for (const key of uploads) ledger[key] = assets[key]!;
    expect(_.sortBy(uploads), step.name).toEqual(step.uploads);
    shown = _.mapValues(next, (key, id) => (!key ? "" : key in ledger ? key : (shown[id] ?? key)));
    layers = next;
  }
});

test("every recorded PNG decodes to its colour", async () => {
  for (const { width, height, rgba, data } of Object.values(fixture.images)) {
    const pixels = await sharp(Buffer.from(data, "base64")).ensureAlpha().raw().toBuffer();
    expect([...pixels]).toEqual(_.flatten(_.times(width * height, () => rgba)));
  }
});
