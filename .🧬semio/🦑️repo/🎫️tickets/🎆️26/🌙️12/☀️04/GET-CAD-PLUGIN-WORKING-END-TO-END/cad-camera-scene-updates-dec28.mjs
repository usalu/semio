/** 🎥️ Measures CAD camera persistence through real selection, Box creation and history. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { close, session, shape, sleep } from "./production/checks-lib.mjs";
import { finishBoxWithPointer } from "./production/box-height-browser.mjs";

const [stage, release, mode = "initial"] = process.argv.slice(2);
assert.ok(stage && /^[a-f0-9]{12}$/u.test(release));
assert.ok(["initial", "moved"].includes(mode));
const index = await readFile(join(stage, "index.html"));
assert.equal(/\/r\/([a-f0-9]{12})\//u.exec(index.toString())?.[1], release);
const { server, origin } = await serveStaticSite(stage);
let s;
const witness = { release, indexSha256: createHash("sha256").update(index).digest("hex"), mode, phases: [] };
let phase = "open";
try {
  s = await session(`${origin}/?plugin=cad&role=editor&example=default`);
  const page = s.page;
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
  const cameraPose = pose => pose?.projection === "perspective" && pose.up === null ? { ...pose, up: [0, 0, 1] } : pose;
  const sameCamera = (a, b) => same(cameraPose(a), cameraPose(b));
  const mark = async (name, accepts = () => true) => {
    phase = name;
    const row = await until(name, accepts);
    witness.phases.push({ name, ...row, ids: row.ids.length });
    console.log(JSON.stringify(witness.phases.at(-1)));
    return row;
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
  await s.settle();
  const candidates = [[125, 309], [120, 330], [140, 320], [130, 300], [145, 312], [115, 315], [105, 320]];
  const hoverSamples = [];
  let picked = null;
  for (const [x, y] of candidates) {
    await page.mouse.move(x, y);
    await sleep(175);
    const row = await read();
    hoverSamples.push({ x, y, id: row?.hovered });
    if (row?.hovered !== boxId) continue;
    await s.click(x, y);
    picked = await mark("trust-pick the exact newly created Box", item => same(item.selected, [boxId]));
    break;
  }
  witness.viewportPicks = hoverSamples;
  if (!picked) failures.push("Could not find a viewport point that painted the newly created Box");
  else if (!sameCamera(picked.viewport, decision.viewport)) failures.push("Picking the Box changed viewport camera");
  await page.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+a`);
  const selected = await mark("select all including the new Box", row => row.selected.includes(boxId) && row.selected.length === row.ids.length);
  const mod = process.platform === "darwin" ? "Meta" : "Control";
  await page.keyboard.press(`${mod}+z`);
  const undone = await mark("undo Box", row => same(row.ids, decision.ids) && !row.selected.includes(boxId) && row.hovered !== boxId);
  await page.keyboard.press(`${mod}+Shift+z`);
  const redone = await mark("redo Box", row => same(row.ids, committed.ids));
  for (const [label, row] of [["footprint", preview], ["commit", created], ["selection", selected], ["undo", undone], ["redo", redone]]) {
    if (!sameCamera(row.viewport, decision.viewport)) failures.push(`${label} changed viewport camera`);
  }
  if (mode === "moved") {
    await s.reload();
    const reloaded = await mark("reloaded Box and camera", row => same(row.ids, redone.ids));
    if (!sameCamera(reloaded.projection, decision.projection) || !sameCamera(reloaded.viewport, decision.viewport)) failures.push("Reload changed the user's camera");
  }
  assert.deepEqual(failures, []);
} catch (error) {
  console.error(JSON.stringify({ phase, error: error.message, faults: s?.logs }));
  process.exitCode = 1;
} finally {
  await s?.close();
  await close();
  server.closeAllConnections();
  await new Promise(resolve => server.close(resolve));
  console.log(JSON.stringify(witness));
}
