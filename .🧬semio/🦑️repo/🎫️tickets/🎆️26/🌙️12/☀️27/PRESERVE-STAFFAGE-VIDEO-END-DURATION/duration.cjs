/** 🎞️ Bundles the actual recording port and measures its downloads in independent browser decoders. */
const assert = require("node:assert/strict");
const { build } = require("esbuild");
const { chromium, webkit } = require("playwright");

(async () => {
  const { outputFiles } = await build({
    stdin: {
      contents: `
        import { browserRecorder, recorderMimes } from './🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📤️downloads/🖼️raster/🟦️.ts';
        import { encodeClip } from './🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎥️video/🟦️.ts';
        Object.assign(globalThis, { browserRecorder, recorderMimes, encodeClip });`,
      resolveDir: process.cwd(),
    },
    platform: "browser",
    bundle: true,
    write: false,
  });
  const encoder = await chromium.launch({ channel: "chrome" });
  const decoder = await webkit.launch();
  try {
    const source = await encoder.newPage();
    const inspect = await decoder.newPage();
    await source.addScriptTag({ content: outputFiles[0].text });
    for (const [format, count, fps, port] of [["mp4", 1, 2, "browser"], ["mp4", 2, 2, "browser"], ["mp4", 8, 4, "browser"], ["webm", 2, 2, "browser"], ["webm", 2, 2, "library"]]) {
      const { mime, bytes } = await source.evaluate(async ({ format, count, fps, port }) => {
        const canvas = document.createElement("canvas");
        canvas.width = canvas.height = 32;
        const context = canvas.getContext("2d");
        const pictures = [];
        for (let index = 0; index < count; index++) {
          context.fillStyle = index % 2 === 0 ? "#b24639" : "#4667c9";
          context.fillRect(0, 0, 32, 32);
          pictures.push(port === "library" ? context.getImageData(0, 0, 32, 32) : new Uint8Array(await (await new Promise(resolve => canvas.toBlob(resolve, "image/png"))).arrayBuffer()));
        }
        const frames = (async function* () { yield* pictures; })();
        const result = port === "library"
          ? await encodeClip(frames, format, { viewpoint: "plan", fps, frameCount: count })
          : await browserRecorder(frames, { widthPx: 32, heightPx: 32 }, fps, recorderMimes(format)[0]);
        return { mime: result.mime, bytes: Array.from(result.bytes) };
      }, { format, count, fps, port });
      const measured = await inspect.evaluate(async ({ mime, bytes }) => {
        const url = URL.createObjectURL(new Blob([Uint8Array.from(bytes)], { type: mime }));
        const video = document.createElement("video");
        video.muted = true;
        try {
          await new Promise((resolve, reject) => {
            video.onloadeddata = resolve;
            video.onerror = () => reject(new Error(String(video.error?.message)));
            video.src = url;
          });
          return { duration: video.duration, width: video.videoWidth, height: video.videoHeight };
        } finally { URL.revokeObjectURL(url); }
      }, { mime, bytes });
      console.log(JSON.stringify({ format, count, fps, port, ...measured }));
      assert.equal(measured.width, 32);
      assert.equal(measured.height, 32);
      assert(Math.abs(measured.duration - count / fps) <= 0.15, `${format} duration ${measured.duration}, expected ${count / fps}`);
    }
  } finally { await Promise.all([encoder.close(), decoder.close()]); }
})().catch(error => { console.error(error); process.exitCode = 1; });
