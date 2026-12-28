/** 🏷️ Third-party check of the shared media-type fixture: `sharp` reads each picture as the type the shell has to state.
 * @see ./🦀️.rs */
import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import law from "../../🧫️fixtures/🏷️picture-media-types/🔣️.json" with { type: "json" };

describe("picture media types", () => {
  test("sharp reads the same type from the content", async () => {
    for (const row of law.cases.filter((row) => row.mediaType.startsWith("image/"))) {
      expect(`image/${(await sharp(Buffer.from(row.bytes, "base64")).metadata()).format}`).toBe(row.mediaType);
    }
  });
});
