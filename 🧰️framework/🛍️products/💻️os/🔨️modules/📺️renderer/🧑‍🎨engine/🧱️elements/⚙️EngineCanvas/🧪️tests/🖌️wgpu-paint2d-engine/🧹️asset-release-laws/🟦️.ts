/** 🧪️ lodash derives each step's uploads and releases from its rows, and Sharp decodes every recorded PNG to its colour. */
import { expect, test } from "bun:test";
import _ from "lodash";
import sharp from "sharp";
import fixture from "./🧫️fixtures/🔣️.json";

test("a step uploads exactly its changed rows and releases exactly its removed keys", () => {
  let previous: Record<string, string> = {};
  for (const step of fixture.steps) {
    const next = step.assets as Record<string, string>;
    expect(_.sortBy(_.keys(_.pickBy(next, (image, key) => previous[key] !== image))), step.name).toEqual(_.sortBy(step.uploads));
    expect(_.sortBy(_.difference(_.keys(previous), _.keys(next))), step.name).toEqual(_.sortBy(step.releases));
    previous = next;
  }
});

test("every recorded PNG decodes to its colour", async () => {
  for (const { width, height, rgba, data } of Object.values(fixture.images)) {
    const pixels = await sharp(Buffer.from(data, "base64")).ensureAlpha().raw().toBuffer();
    expect([...pixels]).toEqual(_.flatten(_.times(width * height, () => rgba)));
  }
});
