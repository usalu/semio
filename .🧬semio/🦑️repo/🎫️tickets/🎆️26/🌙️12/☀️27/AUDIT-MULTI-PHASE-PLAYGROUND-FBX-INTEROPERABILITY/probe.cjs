/** 🎬️ Exports a real mixed-phase route and inspects it with independent Three.js readers. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { chromium, webkit } = require("playwright");
const origin = process.argv[2];
const engine = process.argv[3] ?? "chromium";
assert(origin, "Pass the exact release origin");

(async () => {
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  const { FBXLoader } = await import("three/examples/jsm/loaders/FBXLoader.js");
  const { AnimationMixer, LoopOnce, Quaternion, Vector3 } = await import("three");
  const browser = await (engine === "webkit" ? webkit : chromium).launch({ headless: true, ...(engine === "webkit" ? {} : { channel: "chrome" }) });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 900 }, locale: "en-US", reducedMotion: "reduce", acceptDownloads: true });
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(new URL("#/playground/plan", origin).href);
    await page.getByRole("searchbox", { name: "Search assets" }).fill("City Car");
    await page.getByRole("button", { name: /^City Car\b/i }).first().click();
    const inspector = page.locator("[data-asset-panel]");
    await inspector.getByRole("button", { name: "Add waypoint", exact: true }).click();
    await inspector.getByRole("button", { name: "Add clip phase", exact: true }).click();
    await inspector.getByLabel("Animation clip 1", { exact: true }).selectOption("park-and-open-hatch");
    await inspector.getByRole("checkbox", { name: "Loop", exact: true }).uncheck();
    const initial = await page.evaluate(() => JSON.parse(localStorage.getItem("semio.staffage.v1")).state.playground.placements[0]);
    const waypoint = inspector.getByLabel("Waypoint 1 X", { exact: true });
    await waypoint.fill((initial.xM + 12).toFixed(2));
    await waypoint.press("Tab");
    const timeline = page.locator("[data-timeline]");
    const slider = timeline.locator('input[type="range"]').first();
    const transport = timeline.getByRole("button", { name: "Play", exact: true });
    const actor = page.locator('[data-stage="plan"] button[data-placement]:visible').first();
    await transport.press("Home");
    await transport.press("Shift+ArrowRight");
    await transport.press("ArrowRight");
    await transport.press("ArrowRight");
    const idle = { time: Number(await slider.inputValue()), x: Number(await actor.getAttribute("data-x-m")) };
    for (let step = 0; step < 3; step++) await transport.press("Shift+ArrowRight");
    const moving = { time: Number(await slider.inputValue()), x: Number(await actor.getAttribute("data-x-m")) };
    await slider.press("End");
    const end = { time: Number(await slider.inputValue()), x: Number(await actor.getAttribute("data-x-m")) };
    assert(Math.abs(idle.time - 0.4) < 0.02 && Math.abs(idle.x - initial.xM) < 0.02);
    assert(Math.abs(moving.time - 1.4) < 0.02 && moving.x > initial.xM + 0.05);
    assert(Math.abs(end.x - (initial.xM + 12)) < 0.02);
    await page.getByRole("link", { name: "3D", exact: true }).click();
    const stage = page.locator('[data-model-playground][data-state="ready"]');
    await stage.waitFor({ timeout: 90000 });
    const read = async (format) => {
      await stage.getByLabel("Format", { exact: true }).selectOption(format);
      const event = page.waitForEvent("download", { timeout: 90000 });
      await stage.getByRole("button", { name: "Export", exact: true }).click();
      return fs.readFileSync(await (await event).path());
    };
    const json = JSON.parse((await read("json")).toString("utf8"));
    const glb = await read("glb"), fbx = await read("fbx");
    const array = (bytes) => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
    const gltf = await new GLTFLoader().parseAsync(array(glb), "");
    const fbxRoot = new FBXLoader().parse(array(fbx), "");
    const animation = json.animations.find((item) => item.id === "timeline");
    const position = animation.tracks.find(({ target }) => target.node === "slot-0" && target.path === "translation");
    const hatch = animation.tracks.find(({ target }) => target.node === "p0-hatch" && target.path === "rotation");
    assert(position && hatch, "Expected route and hatch tracks");
    const timelineEnd = animation.durationS;
    const times = [...new Set([0, 0.4, 1.4, timelineEnd * 0.5, timelineEnd * 0.75, timelineEnd - 0.001])].sort((a, b) => a - b).filter((time) => time >= 0 && time <= timelineEnd);
    const sample = (track, time, width, rotation = false) => {
      const keys = track.keys.map((index) => animation.times[index]);
      let index = 0;
      while (index + 1 < keys.length && keys[index + 1] <= time) index++;
      const a = track.values.slice(index * width, (index + 1) * width);
      if (index + 1 === keys.length || track.interpolation === "step") return a;
      const b = track.values.slice((index + 1) * width, (index + 2) * width), weight = (time - keys[index]) / (keys[index + 1] - keys[index]);
      return rotation ? new Quaternion(...a).slerp(new Quaternion(...b), weight).toArray() : a.map((value, i) => value + (b[i] - value) * weight);
    };
    const reader = (root, clip) => {
      const mixer = new AnimationMixer(root), action = mixer.clipAction(clip);
      action.setLoop(LoopOnce, 1); action.clampWhenFinished = true; action.play();
      return (time) => {
        mixer.setTime(time); root.updateMatrixWorld(true);
        const actor = root.getObjectByName("slot-0"), flap = root.getObjectByName("p0-hatch");
        assert(actor && flap, "Expected the actor and hatch nodes");
        return { actor: actor.getWorldPosition(new Vector3()).toArray(), hatch: flap.quaternion.toArray() };
      };
    };
    const g = reader(gltf.scene, gltf.animations[0]), f = reader(fbxRoot, fbxRoot.animations[0]);
    const output = times.map((time) => ({ time, expected: { actor: sample(position, time, 3), hatch: sample(hatch, time, 4, true) }, glb: g(time), fbx: f(time) }));
    let positionError = 0, rotationError = 0;
    for (const point of output) for (const result of [point.glb, point.fbx]) {
      positionError = Math.max(positionError, new Vector3(...result.actor).distanceTo(new Vector3(...point.expected.actor)));
      rotationError = Math.max(rotationError, new Quaternion(...result.hatch).normalize().angleTo(new Quaternion(...point.expected.hatch).normalize()));
    }
    assert(positionError < 1e-4, `Position error ${positionError}`);
    assert(rotationError < 1e-3, `Hatch rotation error ${rotationError}`);
    assert(Math.abs(output.find((point) => point.time === 0.4).fbx.actor[2] - idle.x) < 0.02);
    assert(Math.abs(output.find((point) => point.time === 1.4).fbx.actor[2] - moving.x) < 0.02);
    assert(Math.abs(output.at(-1).fbx.actor[2] - end.x) < 0.02);
    const hatchAngle = new Quaternion(...output[0].fbx.hatch).normalize().angleTo(new Quaternion(...output.at(-1).fbx.hatch).normalize()) * 180 / Math.PI;
    assert(Math.abs(hatchAngle - 100) < 0.1, `Hatch rotation ${hatchAngle}`);
    assert(Math.abs(gltf.animations[0].duration - timelineEnd) < 1e-5 && Math.abs(fbxRoot.animations[0].duration - timelineEnd) < 1e-5);
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ engine, placement: { xM: initial.xM, zM: initial.zM }, plan: { idle, moving, end }, duration: timelineEnd, glbDuration: gltf.animations[0].duration, fbxDuration: fbxRoot.animations[0].duration, positionError, rotationError, hatchAngle, samples: output }));
  } finally { await browser.close(); }
})().catch((error) => { console.error(error); process.exitCode = 1; });
