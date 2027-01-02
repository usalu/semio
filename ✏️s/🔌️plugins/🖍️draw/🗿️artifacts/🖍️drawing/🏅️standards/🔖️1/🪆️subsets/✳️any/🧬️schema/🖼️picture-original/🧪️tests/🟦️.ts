/** 🧪️ Admission of original pictures against fixtures that `sharp` and `@noble/hashes` produced, the TypeScript twin of the
 * Rust unit tests. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import sharp from "sharp";
import { PICTURE_TEXTS, PictureAdmissionJob, PictureRefusal, probePicture } from "../🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json";
import schema from "../🔣️.json";

const file = (hex: string, padTo = 0) => {
  const bytes = Uint8Array.from(hex.match(/../g)!, (pair) => Number.parseInt(pair, 16));
  const out = new Uint8Array(Math.max(padTo, bytes.length));
  out.set(bytes);
  return out;
};

test("an admitted picture names the upright extent and the addresses of the original", () => {
  const valid = new Ajv2020().compile(schema);
  for (const { name, file: hex, padTo, expected } of fixtures.admitted) {
    const bytes = file(hex, padTo);
    const { mediaType, storedWidth, storedHeight, width, height, orientation, byteSize, root, chunks, rootBytes } = expected;
    expect(probePicture(bytes), name).toEqual({ mediaType, storedWidth, storedHeight, width, height, orientation } as never);
    const job = new PictureAdmissionJob(bytes, fixtures.limits);
    let steps = 1;
    while (job.advance()) steps++;
    expect(steps, name).toBe(chunks.length);
    expect(job.progress, name).toEqual({ completed: byteSize, total: byteSize });
    const admitted = job.finish([], 0);
    expect(admitted.asset, name).toEqual({ width, height, root, byteSize, mediaType } as never);
    expect(valid(admitted.asset), name).toBe(true);
    expect(admitted.chunks, name).toEqual(chunks);
    expect(Array.from(admitted.rootBytes), name).toEqual(Array.from(file(rootBytes)));
  }
});

test("a refused picture answers its code with English and German text", () => {
  for (const row of fixtures.refused as readonly any[]) {
    let code = "";
    try {
      const job = new PictureAdmissionJob(file(row.file), { ...fixtures.limits, ...row.limits });
      while (job.advance());
      job.finish(row.held ?? [], row.unconfirmedBytes ?? 0);
    } catch (error) {
      code = (error as PictureRefusal).code;
      expect((error as PictureRefusal).notice).toEqual(PICTURE_TEXTS[row.code as keyof typeof PICTURE_TEXTS]);
    }
    expect(code, row.name).toBe(row.code);
  }
});

test("WebP still inspection follows the shared container cases", () => {
  for (const row of fixtures.webpInspection) {
    const result = probePicture(file(row.file));
    expect(result && [result.storedWidth, result.storedHeight], row.name).toEqual(row.width ? [row.width, row.height] : null);
    if (row.orientation) expect([result!.orientation, result!.width, result!.height]).toEqual([row.orientation, row.height, row.width]);
  }
});

test("WebP metadata does not admit a picture before renderer support", () => {
  const row = fixtures.webpInspection[0]!;
  expect(probePicture(file(row.file))?.mediaType).toBe("image/webp");
  expect(() => new PictureAdmissionJob(file(row.file), fixtures.limits)).toThrow(PictureRefusal);
});

test("WebP EXIF orientation agrees with sharp", async () => {
  for (const orientation of [1, 2, 3, 4, 5, 6, 7, 8]) {
    const bytes = await sharp(Buffer.from([40, 80, 120, 60, 90, 130]), { raw: { width: 2, height: 1, channels: 3 } }).withMetadata({ orientation }).webp({ lossless: true }).toBuffer();
    const metadata = await sharp(bytes).metadata(), header = probePicture(bytes)!;
    expect(header.orientation).toBe(metadata.orientation ?? 1);
    expect([header.storedWidth, header.storedHeight]).toEqual([metadata.width, metadata.height]);
  }
});
