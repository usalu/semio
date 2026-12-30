/** 🎬️ Uses an independent WebKit decoder to read the MP4 produced by Firefox. */
const assert = require("node:assert/strict");
const { readFile } = require("node:fs/promises");
const { webkit } = require("playwright");

(async () => {
  const browser = await webkit.launch({ headless: true });
  try {
    const page = await browser.newPage();
    const data = (await readFile(process.argv[2])).toString("base64");
    const video = await page.evaluate(async (encoded) => {
      const clip = document.createElement("video");
      clip.muted = true;
      const object = URL.createObjectURL(new Blob([Uint8Array.from(atob(encoded), (char) => char.charCodeAt(0))], { type: "video/mp4" }));
      function event(name) {
        return new Promise((resolve, reject) => {
          const timeout = setTimeout(() => reject(Error("Media " + name + " timed out")), 10000);
          clip.addEventListener(name, () => { clearTimeout(timeout); resolve(); }, { once: true });
          clip.addEventListener("error", () => { clearTimeout(timeout); reject(Error(clip.error?.message)); }, { once: true });
        });
      }
      try {
        const ready = event("loadeddata");
        clip.src = object;
        await ready;
        const canvas = document.createElement("canvas");
        canvas.width = clip.videoWidth;
        canvas.height = clip.videoHeight;
        const ctx = canvas.getContext("2d");
        async function sample(seconds) {
          const seeked = event("seeked");
          clip.currentTime = seconds;
          await seeked;
          ctx.drawImage(clip, 0, 0);
          const pixels = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
          let hash = 0;
          for (let i = 0; i < pixels.length; i++) hash = (Math.imul(hash, 31) + pixels[i]) | 0;
          return hash;
        }
        const start = await sample(0.06);
        const end = await sample(0.42);
        return { duration: clip.duration, width: clip.videoWidth, height: clip.videoHeight, different: start !== end };
      } finally { URL.revokeObjectURL(object); }
    }, data);
    assert(Math.abs(video.duration - 0.5) <= 0.025);
    assert(video.width > 0 && video.height > 0);
    assert(video.different, "decoded frames must change with the walking clip");
    console.log(JSON.stringify(video));
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
