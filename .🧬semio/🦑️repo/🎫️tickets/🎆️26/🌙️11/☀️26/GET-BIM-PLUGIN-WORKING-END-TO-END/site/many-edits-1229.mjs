/** 🧱️ Twenty walls in a row in the Family House x3 without waiting for any of them, with undo, redo and a drag after every fifth: is every one in the model, the plan and 3D, and again after a reload?
 * Per edit: when the count in Properties states it (stored) and when its middle shows in the plan (drawn). usage: BASE=url bun many-edits-1229.mjs  (writes acc1229/many/<port>/result.json) */
import { launch, visit, out, save, copiesFile, TAG } from "./lib-1229.mjs";
import { installProbe, messageBytes, readDue } from "../bim-editor-speed.ts";

const folder = out("many", TAG), result = { base: TAG, events: [] };
const keep = () => save(folder, "result.json", result);
const browser = await launch();
const made = await copiesFile(browser, folder, 3, 20);
const run = await visit(browser, folder), { page, driver } = run;
result.console = []; page.on("console", (line) => ["error", "warning"].includes(line.type()) && !/CLIPDIAG/.test(line.text()) && result.console.push([Date.now(), line.text().slice(0, 250)]));
await page.addInitScript(`(${installProbe})(${messageBytes}, false, ${readDue})`);
await page.reload(); await run.ready();
try {
  await run.importFile(made.file); await run.untilWalls(made.walls); await page.waitForTimeout(30000);
  result.base_walls = made.walls;
  await driver.focus("plan"); await driver.idle(); await page.waitForTimeout(3000);
  await run.shot("before");
  const area = await driver.surface("plan").boundingBox();
  const at = (fx, fy) => [area.x + area.width * fx, area.y + area.height * fy];
  const chains = [0.06, 0.13, 0.2, 0.27].map((fy) => Array.from({ length: 6 }, (_, i) => at(0.14 + i * 0.12, fy + (i % 2 ? 0.035 : 0))));
  const middles = chains.flatMap((points) => points.slice(1).map((b, i) => [(points[i][0] + b[0]) / 2, (points[i][1] + b[1]) / 2]));
  await page.evaluate((middles) => {
    const log = window.__log = { counts: [], drawn: middles.map(() => null), lost: [], world: [] };
    const patch = () => middles.map(([x, y]) => {
      const scratch = document.createElement("canvas"); scratch.width = scratch.height = 7; const context = scratch.getContext("2d", { willReadFrequently: true });
      for (const canvas of document.querySelectorAll('[data-surface-id="window:bim-edit-plan"] canvas')) { const box = canvas.getBoundingClientRect(); if (!box.width) continue; const sx = canvas.width / box.width, sy = canvas.height / box.height; context.drawImage(canvas, (x - box.left - 3) * sx, (y - box.top - 3) * sy, 7 * sx, 7 * sy, 0, 0, 7, 7); }
      return context.getImageData(0, 0, 7, 7).data;
    });
    const base = patch(); let last = "", revision = "";
    log.timer = setInterval(() => {
      const text = /(\d+) elements · \d+ selected/.exec(document.body.textContent)?.[1] ?? "";
      if (text && text !== last) { last = text; log.counts.push([Date.now(), Number(text)]); }
      patch().forEach((data, i) => { let differs = 0; for (let k = 0; k < data.length; k += 4) if (Math.abs(data[k] - base[i][k]) + Math.abs(data[k + 1] - base[i][k + 1]) + Math.abs(data[k + 2] - base[i][k + 2]) + Math.abs(data[k + 3] - base[i][k + 3]) > 96) differs += 1; if (differs > 4) log.drawn[i] ??= Date.now(); else if (log.drawn[i] && !log.lost.some((l) => l[1] === i)) log.lost.push([Date.now(), i]); });
      const now = document.querySelector('[data-surface-id="window:bim-edit-world"]')?.getAttribute("data-world-geometry-revision") ?? "";
      if (now !== revision) { revision = now; log.world.push([Date.now(), now]); }
    }, 100);
  }, middles);
  const event = (what, extra = {}) => { result.events.push({ what, at: Date.now(), ...extra }); };
  const step = () => page.waitForTimeout(150);
  let number = 0;
  for (const [index, points] of chains.entries()) {
    await driver.arm("w"); if (!index) await run.shot("armed");
    await page.mouse.click(...points[0]); await step();
    for (const point of points.slice(1)) { event("wall", { number: number++ }); await page.mouse.click(...point); await step(); }
    await run.shot(`chain-${index}-clicked`);
    await page.keyboard.press("Escape"); await page.keyboard.press("Escape");
    for (const [key, what] of [["ControlOrMeta+z", "undo"], ["ControlOrMeta+z", "undo"], ["ControlOrMeta+Shift+z", "redo"], ["ControlOrMeta+Shift+z", "redo"]]) { event(what); await page.keyboard.press(key); await step(); }
    const from = [(points[0][0] + points[1][0]) / 2, (points[0][1] + points[1][1]) / 2];
    event("drag", { chain: index });
    await page.mouse.move(...from); await page.mouse.down(); await page.mouse.move(from[0], from[1] - 14, { steps: 5 }); await page.mouse.up(); await step();
    await page.keyboard.press("Escape"); await page.keyboard.press("Escape");
    keep();
  }
  result.inputDone = Date.now(); await run.shot("input-done");
  for (let waited = 0; waited < 180; waited += 3) {
    await page.waitForTimeout(3000);
    const state = await page.evaluate(() => window.__log);
    Object.assign(result, { counts: state.counts, drawn: state.drawn, lost: state.lost, world: state.world });
    keep();
    if (state.counts.at(-1)?.[1] === state.counts[0]?.[1] + 20 && waited >= 30) break;
  }
  await run.shot("settled");
  const summarise = (model) => { const mine = Object.entries(model.walls).filter(([id]) => !made.data.walls[id]); return { walls: Object.keys(model.walls).length, added: mine.length, axes: mine.map(([id, wall]) => [id, wall.axis ?? wall.path ?? wall.start]) }; };
  const wallNodes = async (name) => { const bytes = await run.download(name, "glb", "world"); return JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString()).nodes.filter((node) => /^wall/.test(node.extras?.id ?? "")).map((node) => node.extras.id); };
  result.live = summarise(await run.model("live.json"));
  result.live.gltfWalls = (await wallNodes("live.glb")).length;
  await driver.show("world"); await run.shot("live-3d"); keep();
  await page.waitForTimeout(8000); await page.reload(); await run.ready(40000);
  result.reload = summarise(await run.model("reload.json"));
  result.reload.gltfWalls = (await wallNodes("reload.glb")).length;
  result.reload.counted = (await driver.counts().catch(() => ({}))).wall;
  await run.shot("reloaded");
} catch (error) { result.stopped = error.message.split("\n")[0]; await run.shot("stopped"); }
result.errors = [...run.errors, ...run.console].slice(0, 40); keep();
await browser.close();
const walls = result.events.filter((e) => e.what === "wall");
for (const [i, e] of walls.entries()) {
  const stored = result.counts?.find(([at, n]) => at >= e.at && n >= result.counts[0][1] + i + 1);
  console.log(`wall ${i + 1}: stored ${stored ? ((stored[0] - e.at) / 1000).toFixed(1) : "never"} s, drawn ${result.drawn?.[i] ? ((result.drawn[i] - e.at) / 1000).toFixed(1) : "never"} s`);
}
console.log(JSON.stringify({ live: result.live && { walls: result.live.walls, added: result.live.added, gltf: result.live.gltfWalls }, reload: result.reload && { walls: result.reload.walls, added: result.reload.added, gltf: result.reload.gltfWalls }, base: result.base_walls, stopped: result.stopped }));
