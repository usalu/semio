/** 🗜️ Subject of the PNG-sequence ZIP: exports the walk cycle, reads the archive with its own central directory parser and CRC-32, and hands the bytes to python's zipfile (🐍️.py).
 * @see ./🥒️.feature */
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { frameName, frameSchedule, writePngSequenceZip } from "../../🔨️modules/📤️export/🎞️frames/🟦️.ts";
import { parseArguments, runExport } from "../../🔨️modules/📤️export/🎬️cli/🟦️.ts";
import { withScratch } from "../🧰️support/🧰️.ts";
import { oracleToolPort } from "../🧰️support/🐍️.ts";

type Manifest = { fps: number; frameCount: number; asset: string; view: string; viewpoint: string; scale: { denominator: number }; frames: { index: number; timeS: number; file: string }[] };

const CRC = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const crc32 = (bytes: Uint8Array): number => { let c = 0xffffffff; for (const byte of bytes) c = CRC[(c ^ byte) & 0xff]! ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };

function read(bytes: Buffer): { bad: string | null; names: string[]; stored: boolean; members: Map<string, Buffer> } {
  const end = bytes.lastIndexOf(Buffer.from([0x50, 0x4b, 0x05, 0x06]));
  const count = bytes.readUInt16LE(end + 10);
  let at = bytes.readUInt32LE(end + 16);
  const names: string[] = [];
  const members = new Map<string, Buffer>();
  let stored = true;
  let bad: string | null = null;
  for (let i = 0; i < count; i++) {
    assert.equal(bytes.readUInt32LE(at), 0x02014b50);
    const method = bytes.readUInt16LE(at + 10);
    const crc = bytes.readUInt32LE(at + 16);
    const size = bytes.readUInt32LE(at + 24);
    const nameLength = bytes.readUInt16LE(at + 28);
    const extra = bytes.readUInt16LE(at + 30) + bytes.readUInt16LE(at + 32);
    const local = bytes.readUInt32LE(at + 42);
    const name = bytes.subarray(at + 46, at + 46 + nameLength).toString("utf8");
    const start = local + 30 + bytes.readUInt16LE(local + 26) + bytes.readUInt16LE(local + 28);
    const data = bytes.subarray(start, start + size);
    if (method !== 0) stored = false;
    if (crc32(data) !== crc && bad === null) bad = name;
    names.push(name);
    members.set(name, data);
    at += 46 + nameLength + extra;
  }
  return { bad, names, stored, members };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "walk-cycle-zip": {
      subject: async () =>
        withScratch(async (out) => {
          const [file] = await runExport(parseArguments(["--style", "realistic", "--asset", "walking-commuter", "--clip", "walk-cycle", "--view", "dark-line", "--viewpoint", "plan", "--scale", "100", "--fps", "12", "--format", "png-sequence", "--out", out, "--language", "en", "--px-per-mm", "2"]), oracleToolPort);
          const bytes = readFileSync(file!);
          const report = read(bytes);
          const manifest = JSON.parse(report.members.get("manifest.json")!.toString("utf8")) as Manifest;
          assert.equal(report.bad, null);
          assert.equal(report.stored, true);
          assert.deepEqual(report.names, ["manifest.json", ...Array.from({ length: 14 }, (_, index) => frameName(index))]);
          assert.ok(file!.includes("-dark-line-realistic-plan-1to100"));
          assert.equal(manifest.fps, 14 / 1.2);
          manifest.frames.forEach((frame, index) => { assert.equal(frame.timeS, index / manifest.fps); assert.equal(frame.file, frameName(index)); });
          const signatures = [...new Set(report.names.filter((name) => name.endsWith(".png")).map((name) => report.members.get(name)!.subarray(0, 8).toString("hex")))];
          return {
            raw: bytes,
            projection: {
              bad: report.bad,
              stored: report.stored,
              names: report.names,
              signatures,
              manifest: { fps: manifest.fps, frameCount: manifest.frameCount, asset: manifest.asset, view: manifest.view, viewpoint: manifest.viewpoint, scale: manifest.scale.denominator },
              frames: manifest.frames.map((frame) => ({ index: frame.index, timeS: frame.timeS, file: frame.file })),
            },
          };
        }),
    },
    "schedule-and-cancellation": {
      subject: async () => {
        const schedule = frameSchedule({ durationS: 0.2, loop: false }, 10);
        const input = { asset: "a", clip: "c", view: "dark-line", viewpoint: "plan", scaleDenominator: 100, widthPx: 1, heightPx: 1, transparent: true } as const;
        const short = async function* (): AsyncGenerator<Uint8Array> { yield new Uint8Array([1]); };
        await assert.rejects(writePngSequenceZip(schedule, input, short()), /schedule needs 3/u);
        const controller = new AbortController();
        controller.abort();
        await assert.rejects(writePngSequenceZip(schedule, input, short(), { signal: controller.signal }));
        const length = await withScratch((directory) => { const file = join(directory, "x.zip"); writeFileSync(file, new Uint8Array(0)); return readFileSync(file).length; });
        return { projection: { shortSourceRefused: true, abortedRejected: true, emptyFileLength: length } };
      },
    },
  },
});
