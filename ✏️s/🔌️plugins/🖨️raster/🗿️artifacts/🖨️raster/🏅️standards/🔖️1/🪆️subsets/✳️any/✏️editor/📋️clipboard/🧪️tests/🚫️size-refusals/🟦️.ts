/** 🧪️ Sharp confirms that no PNG of the recorded image fits the refused cap, and the code is a classified notice. */
import { expect, test } from "bun:test";
import sharp from "sharp";

import notices from "../../../../🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

test("the refused cap is below every PNG of the image", async () => {
  const png = await sharp({ create: { ...fixture.image, channels: 4, background: "#000000" } })
    .png({ compressionLevel: 9 })
    .toBuffer();
  expect(png.length).toBeGreaterThan(fixture.wireMaximum);
});

test("the refusal code is one the fault notices classify", () => {
  expect(JSON.stringify(notices)).toContain(`"${fixture.code}"`);
});
