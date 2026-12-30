/** 🧪️ Opens a real ranged playground GLB and checks its decoded animation inputs. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const validator = require("gltf-validator");
const { chromium, webkit } = require("playwright");
const [origin, selected = "chromium"] = process.argv.slice(2);
assert(origin, "Pass the exact site origin");

(async () => {
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  const browser = await (selected === "webkit" ? webkit : chromium).launch({ headless: true, ...(selected === "webkit" ? {} : { channel: "chrome" }) });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US", acceptDownloads: true });
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(new URL("#/playground/plan", origin).href);
    await page.getByRole("searchbox", { name: "Search assets" }).fill("City Car");
    await page.getByRole("button", { name: /^City Car\b/i }).first().click();
    await page.getByRole("button", { name: "Add waypoint", exact: true }).click();
    await page.getByRole("link", { name: "3D", exact: true }).click();
    const model = page.locator("[data-model-playground]");
    await page.waitForFunction(() => document.querySelector("[data-model-playground]")?.getAttribute("data-state") === "ready", null, { timeout: 90000 });
    if (process.env.SEARCH_COLLISION) {
      await model.getByLabel("Format", { exact: true }).selectOption("json");
      const request = page.waitForEvent("download", { timeout: 90000 });
      await model.getByRole("button", { name: "Export", exact: true }).click();
      const neutral = JSON.parse(fs.readFileSync(await (await request).path(), "utf8"));
      const animation = neutral.animations.find((item) => item.id === "timeline");
      const rates = [];
      for (let fps = 1; fps <= 60; fps++) {
        const grid = Array.from({ length: Math.floor(animation.durationS * fps) + 1 }, (_, index) => index / fps);
        let collisions = 0;
        for (const track of animation.tracks) {
          const times = [...track.keys.map((index) => animation.times[index]), ...grid].sort((a, b) => a - b);
          for (let i = 1; i < times.length; i++) if (times[i] - times[i - 1] > 1e-12 && Math.fround(times[i]) === Math.fround(times[i - 1])) collisions++;
        }
        if (collisions) rates.push({ fps, collisions });
      }
      console.log(JSON.stringify({ rateCandidates: rates }));
      if (process.env.FPS) await model.getByLabel("Sampling rate", { exact: true }).fill(process.env.FPS);
    }
    await model.getByLabel("Format", { exact: true }).selectOption("glb");
    const controls = { start: await model.getByLabel("Start", { exact: true }).inputValue(), end: await model.getByLabel("End", { exact: true }).inputValue(), fps: await model.getByLabel("Sampling rate", { exact: true }).inputValue() };
    const download = page.waitForEvent("download", { timeout: 90000 });
    await model.getByRole("button", { name: "Export", exact: true }).click();
    const bytes = fs.readFileSync(await (await download).path());
    const report = await validator.validateBytes(new Uint8Array(bytes), { maxIssues: 0 });
    const gltf = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "");
    const bad = gltf.animations.flatMap((clip) => clip.tracks.flatMap((track) => Array.from(track.times).slice(1).flatMap((time, index) => time <= track.times[index] ? [{ track: track.name, index, time }] : [])));
    const position = gltf.animations[0].tracks.find((track) => track.name.includes("slot-0") && track.name.endsWith(".position"));
    assert(position);
    const first = Array.from(position.values.slice(0, 3)), last = Array.from(position.values.slice(-3));
    assert(Math.hypot(...last.map((value, index) => value - first[index])) > 0.1);
    assert(Math.abs(gltf.animations[0].duration - (Number(controls.end) - Number(controls.start))) < 1e-5);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine: selected, controls, animations: gltf.animations.length, duration: gltf.animations[0]?.duration, first, last, invalidTimes: bad.length, firstInvalid: bad[0] ?? null, validatorErrors: report.issues.numErrors, firstError: report.issues.messages.find((issue) => issue.severity === 0) ?? null }));
    if (process.env.EXPECT_VALID) { assert.equal(bad.length, 0); assert.equal(report.issues.numErrors, 0); }
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
