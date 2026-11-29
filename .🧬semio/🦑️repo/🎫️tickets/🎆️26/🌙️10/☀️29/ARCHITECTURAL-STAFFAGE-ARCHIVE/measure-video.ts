/** Re-measures the CLI video exports (mp4, webm) of the archive: runExport with the oracle tool port, then PyAV facts and decoded frames (distinct, non-blank). Usage: repo tools exec --light bun -- measure-video.ts <out.json> */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { frameSchedule } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎞️frames/🟦️.ts";
import { parseArguments, runExport } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🟦️.ts";
import { ffmpegBytes, oracleToolPort, probeVideo } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🐍️.ts";

const cases = [
  ["walking-commuter", "walk-cycle", "50"], ["hedgehog", "forage-walk", "20"], ["fig-tree", "wind-sway", "100"],
  ["city-bicycle", "ride-loop", "50"], ["tower-crane", "lift-and-traverse", "500"],
] as const;
const root = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "video-"));
const rows: unknown[] = [];
for (const [asset, clip, scale] of cases) for (const format of ["mp4", "webm"]) {
  const out = join(root, asset, format); mkdirSync(out, { recursive: true });
  const started = performance.now();
  try {
    const [file] = await runExport(parseArguments(["--asset", asset, "--clip", clip, "--view", "dark-solid", "--viewpoint", "elevation", "--scale", scale, "--fps", "12", "--format", format, "--out", out, "--lang", "en", "--px-per-mm", "2"]), oracleToolPort);
    const wall = (performance.now() - started) / 1000;
    const video = probeVideo(file!);
    const raw = ffmpegBytes(["-v", "error", ...(format === "webm" ? ["-c:v", "libvpx-vp9"] : []), "-i", file!, "-f", "rawvideo", "-pix_fmt", "rgba", "pipe:1"]);
    const size = video.width * video.height * 4, count = raw.length / size;
    const hashes = new Set<string>(); const nonBlank: number[] = []; const transparent: number[] = [];
    for (let n = 0; n < count; n += 1) {
      const frame = raw.subarray(n * size, (n + 1) * size); hashes.add(createHash("sha1").update(frame).digest("hex"));
      let ink = 0, clear = 0; for (let p = 0; p < size; p += 4) { if (frame[p + 3] === 0) clear += 1; else if (frame[p] < 240 || frame[p + 1] < 240 || frame[p + 2] < 240) ink += 1; }
      nonBlank.push(ink / (size / 4)); transparent.push(clear / (size / 4));
    }
    const sampled = [0, Math.floor(count / 2), count - 1];
    const sample = (index: number) => { const dir = join(root, asset, format); const png = join(dir, "sample-" + index + ".png"); ffmpegBytes(["-v", "error", "-y", ...(format === "webm" ? ["-c:v", "libvpx-vp9"] : []), "-i", file!, "-vf", "select=eq(n\\," + index + ")", "-frames:v", "1", png]); return png; };
    const durations = [...video.packetTimesS].sort((a, b) => a - b);
    rows.push({ asset, clip, scale, format, file, bytes: execFileSync("stat", ["-f", "%z", file!]).toString().trim(), wallS: +wall.toFixed(1), codec: video.codec, pix: video.pixelFormat, size: [video.width, video.height], rFrameRate: video.rFrameRate, alphaMode: video.tags.alpha_mode ?? video.tags.ALPHA_MODE ?? null, durationS: video.durationS, framesRead: video.framesRead, decoded: count, distinctFrames: hashes.size, minInk: Math.min(...nonBlank), maxInk: Math.max(...nonBlank), meanTransparent: transparent.reduce((a, b) => a + b, 0) / count, maxGapErrorS: Math.max(...durations.slice(1).map((t, i) => Math.abs(t - durations[i]! - 1 / 12))), sampled: sampled.map(sample) });
  } catch (error) { rows.push({ asset, clip, scale, format, error: String(error).slice(0, 400) }); }
  console.error(asset, format, JSON.stringify(rows.at(-1)).slice(0, 300));
}
writeFileSync(process.argv[2]!, JSON.stringify(rows, null, 1));
console.error("schedule check", frameSchedule({ durationS: 1.2, loop: true }, 12).count);
