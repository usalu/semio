/** 🧪️ Private metadata removal against the shared cases, with `sharp` (libvips) as the independent reader and decoder. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import { MetadataRemovalJob, removeImageMetadata } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import law from "./🧫️fixtures/🔣️.json";

const bytesOf = (hex: string) => Uint8Array.from(hex.match(/../g) ?? [], (pair) => Number.parseInt(pair, 16));
const hexOf = (bytes: Uint8Array) => Buffer.from(bytes).toString("hex");
const traced = (bytes: Uint8Array) => law.traces.filter((trace) => Buffer.from(bytes).includes(Buffer.from(trace, "hex")));
const pixels = async (bytes: Uint8Array) => {
  const { data, info } = await sharp(bytes).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  return { width: info.width, height: info.height, data: data.toString("hex") };
};

test("the fixture follows its schema", () => {
  expect(new Ajv().validate(schema, law)).toBe(true);
});

test("every shared case is cleaned byte for byte, whole and in small steps", () => {
  for (const row of law.cases) {
    const source = bytesOf(row.source);
    expect([row.name, hexOf(removeImageMetadata(source))]).toEqual([row.name, row.cleaned]);
    for (const step of [1, 7]) {
      const job = new MetadataRemovalJob(source);
      let consumed = 0;
      while (!job.advance(step)) {
        expect(job.consumed).toBeGreaterThan(consumed);
        consumed = job.consumed;
      }
      const image = job.result();
      expect([row.name, step, hexOf(image.bytes())]).toEqual([row.name, step, row.cleaned]);
      const chunked = new Uint8Array(image.byteLength);
      for (let at = 0; at < chunked.length; at += 5) image.read(at, chunked.subarray(at, at + 5));
      expect(hexOf(chunked)).toBe(row.cleaned);
    }
    expect([row.name, traced(bytesOf(row.cleaned))]).toEqual([row.name, []]);
    expect(hexOf(removeImageMetadata(bytesOf(row.cleaned)))).toBe(row.cleaned);
  }
});

test("sharp sees the same picture, orientation and density and no private block", async () => {
  for (const row of law.cases.filter((row) => row.decodes)) {
    const source = bytesOf(row.source), cleaned = removeImageMetadata(source);
    const metadata = await sharp(cleaned).metadata();
    expect([row.name, metadata.format, metadata.xmp, metadata.iptc, metadata.comments]).toEqual([row.name, row.format, undefined, undefined, undefined]);
    if (row.orientation) expect([row.name, metadata.orientation]).toEqual([row.name, row.orientation]);
    if (row.density) expect([row.name, metadata.density]).toEqual([row.name, row.density]);
    if (!row.name.includes("profile")) expect([row.name, await pixels(cleaned)]).toEqual([row.name, await pixels(source)]);
  }
});

test("a file sharp wrote with position, owner, profile and XMP loses all but the look", async () => {
  const base = () => sharp(Buffer.alloc(32 * 16 * 3, 0).map((_, at) => (at * 7) % 251), { raw: { width: 32, height: 16, channels: 3 } });
  const tagged = () =>
    base()
      .withExif({ IFD0: { Artist: "Ada Trace", Copyright: "TRACE-OWNER" }, IFD2: { BodySerialNumber: "SN-TRACE-4711" }, IFD3: { GPSLatitudeRef: "N", GPSLatitude: "47/1 22/1 3612/100" } })
      .withXmp('<?xpacket begin=""?><x:xmpmeta xmlns:x="adobe:ns:meta/">TRACE-XMP</x:xmpmeta>')
      .withIccProfile("p3")
      .withMetadata({ orientation: 6, density: 254 });
  for (const source of [await tagged().jpeg().toBuffer(), await tagged().jpeg({ progressive: true }).toBuffer(), await tagged().png().toBuffer(), await tagged().webp().toBuffer()]) {
    const before = await sharp(source).metadata(), cleaned = removeImageMetadata(new Uint8Array(source)), after = await sharp(cleaned).metadata();
    expect(traced(new Uint8Array(source)).length).toBeGreaterThan(0);
    expect(traced(cleaned)).toEqual([]);
    expect([after.format, after.orientation, after.xmp, after.iptc]).toEqual([before.format, 6, undefined, undefined]);
    expect(after.icc).toEqual(before.icc);
    if (after.format !== "webp") expect(after.density).toBe(before.density);
    expect(await pixels(cleaned)).toEqual(await pixels(source));
  }
});
