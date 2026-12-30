import { CURRENT_BYTE_RANGE_MAXIMUM_BYTES, decodeRetainedByteRangePlan, type beginCurrentByteFileReadV1 } from "@semio-tech/framework/browser-bundle/document-query";
import { BYTE_CHUNK_BYTES } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import type { SegmentedDownloadSinkFactory } from "../../../../📤️SegmentedDownload/🟦️.ts";

const maximumDownloadBytes = 32 * 1024 * 1024;
const invalidFilename = /[/\\\u0000-\u001f\u007f-\u009f:]/;
const mediaTypePattern = /^[a-z0-9][a-z0-9!#$&^_.+-]{0,126}\/[a-z0-9][a-z0-9!#$&^_.+-]{0,126}$/i;

type Delivery = Readonly<{
  signal: AbortSignal;
  active: () => boolean;
  beginRead: (revision: string) => ReturnType<typeof beginCurrentByteFileReadV1>;
  sinkFactory: SegmentedDownloadSinkFactory;
  progress: (done: number, total: number) => void;
}>;

/** 📤 Streams only the admitted interval and closes the sink while the original document still owns it. */
export async function deliverRetainedByteRangeV1(filename: string, mimeType: string, data: string, delivery: Delivery): Promise<number> {
  const { signal, active, beginRead, sinkFactory, progress } = delivery;
  const assertActive = () => {
    signal.throwIfAborted();
    if (!active()) throw Error("retained-byte-range.owner-retired");
  };
  assertActive();
  if (filename.trim().length === 0 || filename === "." || filename === ".." ||
      new TextEncoder().encode(filename).length > 255 || invalidFilename.test(filename) || !mediaTypePattern.test(mimeType)) {
    throw Error("retained-byte-range.invalid-download");
  }
  const { revision, url, from, to } = decodeRetainedByteRangePlan(data);
  const size = to - from;
  if (size > maximumDownloadBytes) throw Error("retained-byte-range.extent");
  const read = await beginRead(revision);
  assertActive();
  const sink = await sinkFactory(filename, mimeType);
  try {
    assertActive();
    progress(0, size);
    let at = from;
    while (at < to) {
      assertActive();
      const maximumEnd = at + CURRENT_BYTE_RANGE_MAXIMUM_BYTES;
      const end = to <= maximumEnd ? to : Math.min(maximumEnd, at + BYTE_CHUNK_BYTES - at % BYTE_CHUNK_BYTES);
      const bytes = await read.readRange(url, at, end, CURRENT_BYTE_RANGE_MAXIMUM_BYTES);
      assertActive();
      if (bytes.length !== end - at) throw Error("retained-byte-range.truncated");
      await sink.write(bytes);
      assertActive();
      at = end;
      progress(at - from, size);
    }
    assertActive();
    await read.assertCurrent(url);
    assertActive();
    await sink.close();
    return size;
  } catch (error) {
    await sink.abort(error).catch(() => undefined);
    throw error;
  }
}
