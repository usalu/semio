/** 🕵️ No trace of a photo's private metadata may reach the document, an export, a saved file or the stored original. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { writeByteFile } from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { removeImageMetadata } from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🟦️.ts";
import { pictureDataUri } from "../../../../../🧬️schema/🖼️picture-pixels/🟦️.ts";
import { DrawingImageImportJob } from "../../🟦️.ts";

const TRACES = ["Ada Trace", "SN-PRIVATE-4711", "PRIVATE-OWNER", "PRIVATE-XMP", "Exif", "xmpmeta"];
const LATITUDE = Buffer.from([47, 0, 0, 0, 1, 0, 0, 0, 22, 0, 0, 0, 1, 0, 0, 0]);
const traced = (bytes: Uint8Array | string) => [...TRACES.map((trace) => Buffer.from(trace)), LATITUDE].filter((trace) => Buffer.from(bytes).includes(trace)).map(String);
const photo = () =>
  sharp(Buffer.alloc(32 * 16 * 3, 0).map((_, at) => (at * 7) % 251), { raw: { width: 32, height: 16, channels: 3 } })
    .withExif({ IFD0: { Artist: "Ada Trace", Copyright: "PRIVATE-OWNER" }, IFD2: { BodySerialNumber: "SN-PRIVATE-4711" }, IFD3: { GPSLatitudeRef: "N", GPSLatitude: "47/1 22/1 3612/100" } })
    .withXmp('<?xpacket begin=""?><x:xmpmeta xmlns:x="adobe:ns:meta/">PRIVATE-XMP</x:xmpmeta>')
    .withMetadata({ orientation: 6 });

test("an imported photo leaves no trace in the document, its export or the saved drawing", async () => {
  for (const [mime, source] of [["image/jpeg", await photo().jpeg().toBuffer()], ["image/png", await photo().png().toBuffer()]] as const) {
    expect(traced(source).length).toBeGreaterThan(0);
    const job = new DrawingImageImportJob({ payload: `data:${mime};base64,${source.toString("base64")}` });
    while (!job.advance().done) {}
    const asset = job.result();
    expect([asset.width, asset.height]).toEqual([16, 32]);
    const exported = Buffer.from(pictureDataUri(asset).split(",")[1]!, "base64");
    expect(traced(exported).filter((trace) => trace !== "Exif")).toEqual([]);
    const metadata = await sharp(exported).metadata();
    expect([metadata.orientation, metadata.xmp, metadata.iptc, metadata.comments]).toEqual([6, undefined, undefined, undefined]);
  }
});

test("the stored original holds no trace in any chunk or root", async () => {
  for (const source of [await photo().jpeg().toBuffer(), await photo().png().toBuffer()]) {
    const cleaned = removeImageMetadata(new Uint8Array(source));
    const stored: Uint8Array[] = [];
    const reference = await writeByteFile(cleaned.length, async (from, to) => cleaned.subarray(from, to), async (blobs) => {
      stored.push(...blobs.map((blob) => blob.bytes));
    });
    stored.push(Buffer.from(reference.root, "hex"));
    expect(traced(Buffer.concat(stored)).filter((trace) => trace !== "Exif")).toEqual([]);
    expect((await sharp(Buffer.from(cleaned)).metadata()).orientation).toBe(6);
  }
});
