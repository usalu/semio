import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./🧫️fixtures/exif.json";

test("the neutral WebP file orientations match Sharp's upright dimensions and RGBA", async () => {
    for (const row of fixture.rows) {
        const source = Buffer.from(row.data);
        expect((await sharp(source).metadata()).orientation).toBe(row.orientation);
        const { data, info } = await sharp(source).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
        expect([info.width, info.height]).toEqual([row.width, row.height]);
        expect(data.equals(Buffer.from(row.rgba))).toBe(true);
    }
});
