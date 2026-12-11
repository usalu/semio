/** 🎞️ Frame schedule exactness and the encoded videos re-read with PyAV (the ffprobe facts) and the pinned ffmpeg of the imageio-ffmpeg wheel; the oracle (🐍️.py) is PyAV itself.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://pyav.basswood-io.com
 */
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { frameSchedule } from "../../🔨️modules/📤️export/🎞️frames/🟦️.ts";
import { encodeClip, videoCapabilities, type VideoFrame } from "../../🔨️modules/📤️export/🎥️video/🟦️.ts";
import { parseArguments, runExport } from "../../🔨️modules/📤️export/🎬️cli/🟦️.ts";
import { ToolMissingError, repoToolPort, type ToolPort } from "../../🔨️modules/📤️export/🔌️tools/🟦️.ts";
import { requireTool, withScratch } from "../🧰️support/🧰️.ts";
import { ffmpegBytes, ffmpegExecutable, oracleToolPort, probeVideo, type VideoReport } from "../🧰️support/🐍️.ts";

const CLI = (format: string, out: string): string[] => ["--style", "realistic", "--asset", "walking-commuter", "--clip", "walk-cycle", "--view", "dark-solid", "--viewpoint", "elevation", "--scale", "50", "--fps", "12", "--format", format, "--out", out, "--language", "en", "--px-per-mm", "4"];
const tools = (): void => {
  requireTool("uv");
  ffmpegExecutable();
};
const rate = (file: VideoReport): number => {
  const [numerator, denominator] = file.rFrameRate.split("/").map(Number);
  return numerator! / denominator!;
};
const spacing = (file: VideoReport): number[] => {
  const times = [...file.packetTimesS].sort((a, b) => a - b);
  return times.slice(1).map((time, index) => time - times[index]!);
};
const round = (value: number, digits = 4): number => Math.round(value * 10 ** digits) / 10 ** digits;
const missing = (tool: string): ToolPort => ({ run: async (name, args, signal) => (name === tool ? Promise.reject(new ToolMissingError(tool)) : oracleToolPort.run(name, args, signal)) });
const failureOf = (tool: string) => withScratch(async (out) => runExport(parseArguments(CLI("mp4", out)), missing(tool)).then(() => null, (error: unknown) => error));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "frame-schedule": {
      subject: () => {
        const looping = frameSchedule({ durationS: 1.2, loop: true }, 25);
        const once = frameSchedule({ durationS: 1.2, loop: false }, 25);
        assert.deepEqual([looping.count, once.count], [30, 31]);
        for (let n = 0; n < once.count; n += 1) assert.ok(Math.abs(once.times[n]! - n / 25) < 5e-13);
        assert.ok(Math.abs(looping.times.at(-1)! - 29 / 25) < 5e-13);
        assert.equal(frameSchedule({ durationS: 0.1, loop: true }, 15).count, 2);
        assert.throws(() => frameSchedule({ durationS: 1, loop: true }, 0));
        assert.throws(() => frameSchedule({ durationS: 0, loop: true }, 25));
        return { projection: { counts: [looping.count, once.count], exactTimes: true, lastLoopingTime: round(looping.times.at(-1)!, 12), shortCount: 2, refusesZeroRate: true, refusesZeroDuration: true } };
      },
    },
    "mp4-export": {
      subject: async () => {
        tools();
        return withScratch(async (out) => {
          const [file] = await runExport(parseArguments(CLI("mp4", out)), oracleToolPort);
          const video = probeVideo(file!);
          assert.equal(video.codec, "h264");
          assert.equal(video.pixelFormat, "yuv420p");
          assert.ok(Math.abs(rate(video) - 14 / 1.2) < 5e-5);
          assert.equal(video.framesRead, 14);
          assert.ok(Math.abs(video.durationS - 1.2) <= 1 / rate(video));
          for (const gap of spacing(video)) assert.ok(Math.abs(gap - 1 / rate(video)) < 5e-5);
          return { projection: { codec: video.codec, pixelFormat: video.pixelFormat, rate: round(rate(video)), framesRead: video.framesRead, durationWithinFrame: true, equalSpacing: true } };
        });
      },
    },
    "webm-export": {
      subject: async () => {
        tools();
        return withScratch(async (out) => {
          const [file] = await runExport(parseArguments(CLI("webm", out)), oracleToolPort);
          const video = probeVideo(file!);
          assert.equal(video.codec, "vp9");
          assert.ok(Math.abs(rate(video) - 14 / 1.2) < 5e-5);
          assert.equal(video.tags.alpha_mode ?? video.tags.ALPHA_MODE, "1");
          assert.equal(video.framesRead, 14);
          const decoded = ffmpegBytes(["-v", "error", "-c:v", "libvpx-vp9", "-i", file!, "-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgba", "pipe:1"]);
          assert.equal(decoded.length, video.width * video.height * 4);
          const alpha = decoded.filter((_, index) => index % 4 === 3);
          assert.ok(alpha.some((value) => value === 0));
          assert.ok(alpha.some((value) => value === 255));
          for (const gap of spacing(video)) assert.ok(Math.abs(gap - 1 / rate(video)) < 0.001);
          return { projection: { codec: video.codec, rate: round(rate(video)), alphaMode: video.tags.alpha_mode ?? video.tags.ALPHA_MODE, framesRead: video.framesRead, decodedSize: true, hasTransparent: true, hasOpaque: true, equalSpacing: true } };
        });
      },
    },
    "first-party-mp4": {
      subject: async () => {
        tools();
        const width = 32, height = 32;
        const frame = (value: number): VideoFrame => { const data = new Uint8ClampedArray(width * height * 4); for (let at = 0; at < data.length; at += 4) data.set([value, 255 - value, 128, at % 8 === 0 ? 255 : 128], at); return { data, width, height }; };
        const source = async function* (): AsyncGenerator<VideoFrame> { for (const value of [10, 10, 80, 200, 200]) yield frame(value); };
        const clip = await encodeClip(source(), "mp4", { viewpoint: "plan", fps: 10, frameCount: 5 });
        assert.equal(clip.alpha, "none");
        assert.equal(clip.frames, 5);
        return withScratch((directory) => {
          const file = join(directory, "first-party.mp4");
          writeFileSync(file, clip.bytes);
          const video = probeVideo(file);
          assert.equal(video.rFrameRate, "10/1");
          assert.equal(video.framesRead, 5);
          ffmpegBytes(["-v", "error", "-i", file, "-f", "null", "-"]);
          assert.equal(readFileSync(file).length, clip.bytes.length);
          return { projection: { alpha: clip.alpha, frames: clip.frames, rFrameRate: video.rFrameRate, framesRead: video.framesRead, decodes: true } };
        });
      },
    },
    "missing-ffmpeg": {
      subject: async () => {
        tools();
        const failure = await failureOf("ffmpeg");
        assert.ok(failure instanceof ToolMissingError);
        const { tool, reason } = failure as ToolMissingError;
        assert.equal(tool, "ffmpeg");
        assert.match(reason.en, /"ffmpeg" is not available/u);
        assert.match(reason.de, /"ffmpeg" ist nicht verfügbar/u);
        return { projection: { error: "ToolMissingError", tool, english: true, german: true } };
      },
    },
    "missing-rsvg": {
      subject: async () => {
        tools();
        const failure = await failureOf("rsvg-convert");
        assert.ok(failure instanceof ToolMissingError);
        assert.match((failure as ToolMissingError).reason.de, /librsvg/u);
        return { projection: { error: "ToolMissingError", tool: (failure as ToolMissingError).tool, germanNamesLibrsvg: true } };
      },
    },
    "tool-port": {
      subject: async () => {
        await assert.rejects(repoToolPort.run("staffage-no-such-tool-xyz", []), (error) => error instanceof ToolMissingError);
        const controller = new AbortController();
        const running = repoToolPort.run(process.execPath, ["-e", "setTimeout(() => {}, 60000)"], controller.signal);
        setTimeout(() => controller.abort(), 200);
        await assert.rejects(running, (error) => (error as Error).name === "AbortError");
        return { projection: { missingProgram: "ToolMissingError", cancelled: "AbortError" } };
      },
    },
    "video-capabilities": {
      subject: () => {
        const caps = videoCapabilities();
        assert.equal(caps.codecs.find((entry) => entry.engine === "first-party")?.available, true);
        assert.ok(caps.codecs.filter((entry) => entry.engine === "MediaRecorder").every((entry) => entry.available === false));
        assert.ok(caps.codecs.filter((entry) => entry.format === "webm").every((entry) => entry.alpha === "unverified"));
        return { projection: { firstParty: true, mediaRecorderAbsent: true, webmAlphaUnverified: true } };
      },
    },
  },
});
