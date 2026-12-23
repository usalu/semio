import { Blob } from "node:buffer";
import { describe, expect, it } from "vitest";
import { avcCodecStringV1, hevcCodecStringV1, probeMp4VideoV1 } from "../🟦️.ts";
import cases from "./🔣️.json";
import phone from "../../../../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📱️phone-video/🔣️.json";

const bytesOf = (base64: string) => new Uint8Array(Buffer.from(base64, "base64"));
const probe = (bytes: Uint8Array) => probeMp4VideoV1(new Blob([bytes]) as unknown as globalThis.Blob, new AbortController().signal);
const hexBytes = (hex: string) => new Uint8Array(Buffer.from(hex, "hex"));

function videoTkhdMatrix(bytes: Uint8Array): number {
  const buffer = Buffer.from(bytes);
  return buffer.indexOf("tkhd", buffer.indexOf("tkhd") + 4) + 4 + 40;
}

describe("phone video container probe", () => {
  it.each(cases.codecStrings)("derives the codec string of $id", (row) => {
    const derive = row.fourcc.startsWith("avc") ? avcCodecStringV1 : hevcCodecStringV1;
    expect(derive(row.fourcc, hexBytes(row.configuration))).toBe(row.expected);
  });

  it.each(phone.clips)("reads $id like the independent demuxer, past its audio track", async (clip) => {
    const track = (await probe(bytesOf(clip.base64)))!;
    expect(track).toMatchObject({ fourcc: clip.codec, codec: clip.codecString, width: clip.width, height: clip.height, rotation: clip.rotation });
    expect(track.samples.map((sample) => ({ size: sample.size, sync: sample.sync }))).toEqual(clip.samples.map(({ size, sync }) => ({ size, sync })));
    track.samples.forEach((sample, index) => expect(sample.timeMs).toBeCloseTo((clip.samples[index]!.presentationTicks * 1000) / clip.timescale, 3));
    const inTimeOrder = track.shownInTimeOrder.map((index) => track.samples[index]!.timeMs);
    expect(inTimeOrder).toEqual([...inTimeOrder].sort((left, right) => left - right));
    expect(inTimeOrder).toHaveLength(clip.samples.length);
  });

  it("skips unknown top-level boxes", async () => {
    const bytes = bytesOf(phone.clips[0]!.base64);
    const unknown = [0, 0, 0, 12, 0x7a, 0x7a, 0x7a, 0x7a, 1, 2, 3, 4];
    const fileType = new DataView(bytes.buffer).getUint32(0);
    const padded = new Uint8Array([...bytes.subarray(0, fileType), ...unknown, ...bytes.subarray(fileType)]);
    expect((await probe(padded))!.samples).toHaveLength(phone.clips[0]!.samples.length);
  });

  it.each(cases.rotations)("reads a %i degree track matrix", async (rotation) => {
    const bytes = bytesOf(phone.clips[0]!.base64);
    const view = new DataView(bytes.buffer);
    const one = 0x00010000;
    const [a, b] = { 0: [one, 0], 90: [0, one], 180: [-one, 0], 270: [0, -one] }[rotation as 0 | 90 | 180 | 270];
    view.setInt32(videoTkhdMatrix(bytes), a!);
    view.setInt32(videoTkhdMatrix(bytes) + 4, b!);
    expect((await probe(bytes))!.rotation).toBe(rotation);
  });

  it("names the codec of a fragmented file without inventing samples", async () => {
    const track = (await probe(bytesOf(phone.fragmented)))!;
    expect(track.family).toBe("avc");
    expect(track.samples).toEqual([]);
  });

  it("answers null for anything that is not a video container", async () => {
    expect(await probe(new TextEncoder().encode("not a real mp4 but bytes exist"))).toBeNull();
  });
});
