/** 🧪️ Previews against the shared cases; opaque whole-factor cases come from lodash. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import { thumbnail, thumbnailSize, THUMBNAIL_SAMPLES, type Sample } from "../../🟦️";

const reader = (source: readonly number[]): Sample => index => [source[index * 4]!, source[index * 4 + 1]!, source[index * 4 + 2]!, source[index * 4 + 3]!];

describe("thumbnail", () => {
  test("shared images", () => {
    for (const row of [...fixture.images, ...fixture.alpha]) {
      expect([...thumbnail(row.width, row.height, row.edge, reader(row.source))!.pixels], `${row.width}x${row.height}`).toEqual(row.pixels);
    }
  });

  test("shared sizes", () => {
    for (const row of fixture.sizes) expect(thumbnailSize(row.width, row.height, row.edge)).toEqual(row.size as never);
  });

  test("the reads stay bounded for a large image", () => {
    let reads = 0;
    thumbnail(4096, 4096, 48, () => {
      reads += 1;
      return [0, 0, 0, 255];
    });
    expect(reads).toBe(48 * 48 * THUMBNAIL_SAMPLES * THUMBNAIL_SAMPLES);
  });
});
