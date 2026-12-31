/** 🎥️ Measures CAD camera persistence through real selection, Box creation and history. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { PerspectiveCamera, Vector3 } from "three";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { close, session, shape, sleep } from "./production/checks-lib.mjs";
import { finishBoxWithPointer } from "./production/box-height-browser.mjs";
import { sameViewportCameraV1 as sameCamera, viewportCameraStayedV1 } from "./production/camera-stability.mjs";

const [stage, release, mode = "initial"] = process.argv.slice(2);
assert.ok(stage && /^[a-f0-9]{12}$/u.test(release));
assert.ok(["initial", "moved"].includes(mode));
const index = await readFile(join(stage, "index.html"));
assert.equal(/\/r\/([a-f0-9]{12})\//u.exec(index.toString())?.[1], release);
const indexSha256 = createHash("sha256").update(index).digest("hex");
if (process.env.CAD_NATIVE_STATIC_SITE === "1") {
  assert.equal(process.env.CAD_EXPECTED_RELEASE, release);
  assert.equal(indexSha256, process.env.CAD_EXPECTED_INDEX_SHA256);
  const manifest = await readFile(join(stage, "semio-site.json"));
  assert.equal(createHash("sha256").update(manifest).digest("hex"), process.env.CAD_EXPECTED_PACKED_SHA256);
}
const { server, origin } = await serveStaticSite(stage);
let s;
const witness = { release, indexSha256, mode, phases: [] };
let phase = "open";
const rigSequence = [];
try {
  s = await session(`${origin}/?plugin=cad&role=editor&example=default`);
  const page = s.page;
  let acceptedRig;
  if (process.env.CAD_CAMERA_RIG_TRACE === "1") {
    await s.context.addInitScript(() => {
      localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1");
      window.cadCameraPointerPath = [];
      const record = (stage) => (event) => {
        if (!event.isTrusted) return;
        const path = event.composedPath().filter(node => node instanceof Element).slice(0, 7).map(node => ({
          tag: node.tagName,
          slot: node.getAttribute("data-slot"),
          surface: node.getAttribute("data-surface-id"),
        }));
        window.cadCameraPointerPath.push({ type: event.type, stage, x: event.clientX, y: event.clientY, path });
        if (window.cadCameraPointerPath.length > 32) window.cadCameraPointerPath.shift();
      };
      for (const type of ["pointermove", "pointerdown", "wheel"]) {
        window.addEventListener(type, record("capture"), true);
        window.addEventListener(type, record("bubble"));
      }
    });
    page.on("console", event => {
      const prefix = "[TRACE] react-world-frame ";
      const text = event.text();
      if (!text.startsWith(prefix)) return;
      const frame = JSON.parse(text.slice(prefix.length));
      if (frame.surfaceId !== "window:cad-play-shape" && frame.windowInstanceId !== "cad-play-shape") return;
      const next = { phase, ...frame.camera };
      if (JSON.stringify(acceptedRig) !== JSON.stringify(next) && rigSequence.length < 64) rigSequence.push(next);
      acceptedRig = next;
    });
  }
  const watchCameras = async () => page.evaluate(selector => {
    window.cadCameraWitnessStop?.();
    const knownHosts = new WeakMap();
    const samples = [];
    let last = "", sequence = 0;
    const sample = () => {
      const host = document.querySelector(selector);
      if (host && !knownHosts.has(host)) knownHosts.set(host, ++sequence);
      const values = {
        host: knownHosts.get(host) ?? null,
        guest: JSON.parse(host?.dataset.cameraJson ?? "null"),
        viewport: JSON.parse(host?.dataset.viewportCameraJson ?? "null"),
        revision: host?.dataset.worldGeometryRevision,
      };
      const key = JSON.stringify(values);
      if (last === key || samples.length >= 64) return;
      last = key;
      samples.push({ time: performance.now(), ...values });
    };
    const observer = new MutationObserver(sample);
    observer.observe(document.body, {
      subtree: true, childList: true, attributes: true,
      attributeFilter: ["data-camera-json", "data-viewport-camera-json"],
    });
    sample();
    window.cadCameraWitnessSamples = samples;
    window.cadCameraWitnessStop = () => observer.disconnect();
  }, shape);
  const read = () => page.locator(shape).evaluateAll(([host]) => host?.dataset.instancesJson === undefined ? null : ({
    projection: JSON.parse(host.dataset.cameraJson ?? "null"),
    viewport: JSON.parse(host.dataset.viewportCameraJson ?? "null"),
    ids: JSON.parse(host.dataset.instancesJson).map(row => row.id).sort(),
    selected: JSON.parse(host.dataset.selectionJson ?? "{}").selectedIds ?? [],
    hovered: host.dataset.hoverPaintId ?? null,
    geometryRevision: host.dataset.worldGeometryRevision,
  }));
  const until = async (label, accepts) => {
    for (let stop = Date.now() + 15000; Date.now() < stop;) {
      const row = await read();
      if (row && accepts(row)) return row;
      await sleep(120);
    }
    throw new Error(`${label}: ${JSON.stringify(await read())}`);
  };
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const mark = async (name, accepts = () => true) => {
    phase = name;
    const row = await until(name, accepts);
    witness.phases.push({ name, ...row, ids: row.ids.length, acceptedRig });
    console.log(JSON.stringify(witness.phases.at(-1)));
    return row;
  };
  const boxHitPoints = async ({ footprint, height }, view) => {
    const area = await page.locator(shape).evaluate(host => {
      const { x, y, width, height } = (host.querySelector("canvas") ?? host).getBoundingClientRect();
      return { x, y, width, height };
    });
    assert.ok(footprint && area.width && area.height && view.projection === "perspective");
    const camera = new PerspectiveCamera(acceptedRig?.fov ?? view.fov, area.width / area.height);
    camera.position.fromArray(acceptedRig?.position ?? view.position);
    camera.up.fromArray(acceptedRig?.up ?? view.up ?? [0, 0, 1]);
    if (acceptedRig?.quaternion) camera.quaternion.fromArray(acceptedRig.quaternion);
    else camera.lookAt(new Vector3().fromArray(view.target));
    camera.zoom = acceptedRig?.zoom ?? view.zoom;
    camera.updateProjectionMatrix();
    camera.updateMatrixWorld(true);
    const { origin, corner } = footprint;
    const project = ([u, v]) => {
      const point = new Vector3(
        origin[0] + (corner[0] - origin[0]) * u,
        origin[1] + (corner[1] - origin[1]) * v,
        origin[2] + height,
      ).project(camera);
      assert.ok(point.z > -1 && point.z < 1, "The committed Box top face must lie inside the camera depth");
      return { x: Math.round(area.x + (point.x + 1) * area.width / 2), y: Math.round(area.y + (1 - point.y) * area.height / 2) };
    };
    return [[0.5, 0.5], [0.25, 0.25], [0.25, 0.75], [0.75, 0.25], [0.75, 0.75]].map(project);
  };
  const measureHit = (point, type) => page.locator(shape).evaluate((host, { point, type }) => {
    const hit = document.elementFromPoint(point.x, point.y);
    const routed = hit?.closest("[data-engagement-viewport]") === host && !hit.closest("button,input,[role=button]");
    if (routed) {
      window.cadCameraTrustedHit = null;
      if (window.cadCameraPointerPath) window.cadCameraPointerPath.length = 0;
      host.addEventListener(type, event => {
        window.cadCameraTrustedHit = { trusted: event.isTrusted, pointerType: event.pointerType, x: event.clientX, y: event.clientY };
      }, { capture: true, once: true });
    }
    return {
      routed,
      stack: document.elementsFromPoint(point.x, point.y).slice(0, 6).map(node => {
        const { x, y, width, height } = node.getBoundingClientRect();
        const style = getComputedStyle(node);
        return { tag: node.tagName, slot: node.getAttribute("data-slot"), className: node.getAttribute("class")?.slice(0, 140), surface: node.getAttribute("data-surface-id"), pointerEvents: style.pointerEvents, position: style.position, x, y, width, height };
      }),
      state: JSON.parse(host.dataset.selectionJson ?? "{}"),
    };
  }, { point, type });
  const pointer = async (point, type) => {
    const hit = await measureHit(point, type);
    if (!hit.routed) return hit;
    if (type === "pointermove") await page.mouse.raw.move(point.x, point.y);
    else await page.mouse.raw.click(point.x, point.y);
    await page.waitForFunction(() => window.cadCameraTrustedHit !== null, undefined, { timeout: 500 }).catch(() => undefined);
    const { pointer, pointerPath } = await page.evaluate(() => ({
      pointer: window.cadCameraTrustedHit,
      pointerPath: window.cadCameraPointerPath?.slice(-4),
    }));
    const trusted = Boolean(pointer?.trusted) || pointerPath?.some(receipt => receipt.type === type && receipt.stage === "capture"
      && receipt.x === point.x && receipt.y === point.y && receipt.path.some(owner => owner.surface === "window:cad-play-shape"));
    return { ...hit, trusted, pointer, pointerPath };
  };
  const waitStep = async pattern => {
    for (let stop = Date.now() + 15000; Date.now() < stop;) {
      if (pattern.test(await s.step())) return;
      await sleep(100);
    }
    throw new Error(`Expected ${pattern}; observed ${await s.step()}`);
  };
  const failures = [];
  await s.open();
  if (process.env.CAD_CAMERA_RIG_TRACE === "1") await watchCameras();
  const booted = await mark("open", row => row.viewport?.position && row.ids.length > 0);
  await s.click(95, 320);
  await sleep(600);
  const focused = await mark("first trusted click");
  if (!sameCamera(booted.viewport, focused.viewport)) failures.push("First trusted click changed viewport camera");
  if (mode === "moved") {
    await page.mouse.move(190, 310);
    await page.mouse.wheel(0, -180);
    await mark("user zoom persisted", row => !sameCamera(row.viewport, focused.viewport) && sameCamera(row.viewport, row.projection));
  }
  const decision = await mark("before creating Box");
  phase = "draw Box";
  await page.keyboard.press("Shift+B");
  await waitStep(/first corner/iu);
  await s.click(95, 320);
  await waitStep(/opposite corner/iu);
  await s.click(150, 342);
  await waitStep(/height/iu);
  const preview = await mark("Box footprint");
  const committed = await finishBoxWithPointer(s, { x: 150, y: 342 }, decision.ids, async () => (await read())?.ids ?? null);
  const boxId = committed.ids.find(id => !decision.ids.includes(id));
  await sleep(850);
  const created = await mark("Box committed", row => row.ids.includes(boxId));
  await waitStep(/^[-–—]$/u);
  await watchCameras();
  const candidates = await boxHitPoints(committed, created.viewport);
  const hoverSamples = [];
  witness.viewportPicks = hoverSamples;
  witness.box = { id: boxId, height: committed.height, footprint: committed.footprint };
  let picked = null, pickedAt = null;
  for (const point of candidates) {
    const started = performance.now();
    const routed = await pointer(point, "pointermove");
    const sample = { ...point, ...routed, id: null };
    hoverSamples.push(sample);
    if (!routed.trusted) continue;
    const deadline = Date.now() + (hoverSamples.length === 1 ? 6000 : 2400);
    do {
      sample.id = (await read())?.hovered;
      if (sample.id === boxId) break;
      await sleep(100);
    } while (Date.now() < deadline);
    sample.elapsedMs = Math.round(performance.now() - started);
    if (sample.id !== boxId) continue;
    const click = await pointer(point, "pointerdown");
    assert.ok(click.trusted, JSON.stringify(click));
    picked = await mark("trust-pick the exact newly created Box", item => same(item.selected, [boxId]));
    pickedAt = point;
    break;
  }
  if (!picked) {
    failures.push("Could not find a viewport point that painted the newly created Box");
    const point = hoverSamples.find(row => row.routed);
    if (point) {
      witness.boxClickWithoutHover = await pointer({ x: point.x, y: point.y }, "pointerdown");
      const cutoff = Date.now() + 5000;
      do {
        witness.boxClickWithoutHover.selection = (await read())?.selected;
        if (same(witness.boxClickWithoutHover.selection, [boxId])) break;
        await sleep(120);
      } while (Date.now() < cutoff);
    }
  }
  else if (!sameCamera(picked.viewport, decision.viewport)) failures.push("Picking the Box changed viewport camera");
  await page.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+a`);
  const selected = await mark("select all including the new Box", row => row.selected.includes(boxId) && row.selected.length === row.ids.length);
  if (pickedAt) {
    await page.mouse.raw.move(pickedAt.x + 1, pickedAt.y);
    await pointer(pickedAt, "pointermove");
    await mark("Box still hovered before stationary undo", row => row.hovered === boxId);
  }
  const mod = process.platform === "darwin" ? "Meta" : "Control";
  await page.keyboard.press(`${mod}+z`);
  const undone = await mark("undo Box", row => same(row.ids, decision.ids) && !row.selected.includes(boxId) && row.hovered !== boxId);
  await page.keyboard.press(`${mod}+Shift+z`);
  const redone = await mark("redo Box", row => same(row.ids, committed.ids));
  const selectionCameras = await page.evaluate(() => {
    window.cadCameraWitnessStop?.();
    return window.cadCameraWitnessSamples;
  });
  witness.selectionCameras = selectionCameras;
  if (selectionCameras.length >= 64 || !viewportCameraStayedV1(decision.viewport, selectionCameras.map(sample => sample.viewport))) {
    failures.push("Viewport camera changed during selection or history");
  }
  for (const [label, row] of [["footprint", preview], ["commit", created], ["selection", selected], ["undo", undone], ["redo", redone]]) {
    if (!sameCamera(row.viewport, decision.viewport)) failures.push(`${label} changed viewport camera`);
  }
  if (mode === "moved") {
    phase = "reload";
    acceptedRig = undefined;
    await s.reload();
    const reloaded = await mark("reloaded Box and camera", row => same(row.ids, redone.ids) && (process.env.CAD_CAMERA_RIG_TRACE !== "1" || acceptedRig));
    if (!sameCamera(reloaded.viewport, decision.viewport)) failures.push("Reload changed the viewport camera");
    const sameRigVector = (key, pose) => acceptedRig?.[key]?.every((value, axis) => Math.abs(value - pose[key][axis]) < 0.001);
    if (acceptedRig && (!sameRigVector("position", decision.viewport) || !sameRigVector("target", decision.viewport))) failures.push("Reload changed the live Three.js camera");
    await mark("reload guest reached the retained starting pose", row => sameCamera(row.projection, decision.projection));
    if (process.env.CAD_CAMERA_RIG_TRACE === "1") witness.pointerBeforeReloadWheel = await page.evaluate(() => window.cadCameraPointerPath);
    await page.mouse.move(190, 310);
    await page.mouse.wheel(0, -180);
    const next = await mark("wheel after reload kept the restored target", row => {
      const dolly = (pose) => Math.hypot(...pose.position.map((value, axis) => value - pose.target[axis]));
      return same(row.viewport?.target, decision.viewport.target) && dolly(row.viewport) < dolly(decision.viewport)
        && sameCamera(row.viewport, row.projection) && (!acceptedRig || sameRigVector("position", row.viewport));
    });
    if (!same(next.ids, redone.ids)) failures.push("Post-reload wheel changed object identities");

  }
  assert.equal(await s.stopped(), null);
  assert.deepEqual(failures, []);
} catch (error) {
  const cameraSequence = await s?.page.evaluate(() => window.cadCameraWitnessSamples).catch(() => undefined);
  console.error(JSON.stringify({ phase, error: error.message, faults: s?.logs, cameraSequence, rigSequence }));
  process.exitCode = 1;
} finally {
  witness.faults = s?.logs ?? [];
  await s?.close();
  await close();
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
  console.log(JSON.stringify(witness));
}
