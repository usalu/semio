/** 🪟 Exercises edited window projections against the mounted world scene and rendered canvas.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> */
import {strict as assert} from "node:assert";
import {mkdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {PNG} from "pngjs";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {example, ready, shows, until} from "./lib.ts";
import {control, families, host, listed, pick, undo} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
import {readFirstVisitFrame, visibleFirstVisitPixels} from "./first-visit-frame.ts";
import {hasProjectionEdges, windowShadeScene} from "./window-shade-scene.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
assert.ok(folder && work, "provide an exported candidate and ticket-generated work folder");
mkdirSync(work, {recursive: true});
const {server, url} = await serveStaticSite(folder), browser = await chromium.launch({headless: true, args});
try {
  const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
  const context = siteContext(page, url + "?plugin=energy", work, "window-shade", {count: 0});
  await page.goto(context.url);
  assert.ok(await ready(context), "Energy editor is ready");
  assert.notEqual(await example(context, /bestest[ -]?600\b/iu), null, "BESTEST 600 example is selected");
  assert.ok(await shows(context, /\bName: BESTEST 600\b/u, 30_000), "BESTEST 600 model is loaded");
  const viewport = host(context);
  assert.ok(await until(() => viewport.evaluate(readFirstVisitFrame).catch(() => null), 30_000, 200), "world frame is available");
  const windows = await listed(context, families().find(family => family.family === "fenestrations")!);
  let fields: [any, any] | undefined;
  for (const window of windows) {
    if (!await pick(context, window.key)) continue;
    const overhang = await control(context, "fenestration.overhang-depth.input"), fin = await control(context, "fenestration.fin-depth.input");
    if (overhang && fin && Number(await overhang.inputValue()) === 0 && Number(await fin.inputValue()) === 0) {fields = [overhang, fin]; break;}
  }
  assert.ok(fields, "example has a window with no projections");
  const read = async () => {
    const [meshes, instances] = await Promise.all([viewport.getAttribute("data-meshes-json"), viewport.getAttribute("data-instances-json")]);
    return windowShadeScene(JSON.parse(meshes ?? "null"), JSON.parse(instances ?? "null"));
  };
  const before = await read();
  assert.ok(before, "initial shade scene is valid");
  const waitFor = async (count: number) => {
    const observed = await until(async () => {const scene = await read(); return scene && Object.keys(scene).length === count ? scene : null;}, 30_000, 200);
    assert.ok(observed, `expected ${count} shade meshes`);
    return observed.value;
  };
  const capture = async (name: string) => {
    const image = await viewport.locator("canvas").first().screenshot({path: join(work, name + ".png"), animations: "disabled"});
    assert.ok(visibleFirstVisitPixels(PNG.sync.read(image)), `${name} canvas has visible contrast`);
  };
  const edit = async (field: any, value: string) => {await field.fill(value); await field.press("Enter");};
  const count = Object.keys(before).length;
  await capture("before");
  await edit(fields[0], "1.2");
  const overhang = await waitFor(count + 1);
  const overhangIds = Object.keys(overhang).filter(id => !(id in before));
  assert.equal(overhangIds.length, 1, "one overhang is added");
  assert.ok(hasProjectionEdges(overhang[overhangIds[0]!]!, 1.2), "both overhang projection edges have the authored depth");
  await edit(fields[1], "0.8");
  const both = await waitFor(count + 3);
  const finIds = Object.keys(both).filter(id => !(id in overhang));
  assert.equal(finIds.length, 2, "two fins are added");
  for (const id of finIds) assert.ok(hasProjectionEdges(both[id]!, 0.8), "both fin projection edges have the authored depth");
  await capture("projections");
  await undo(context);
  assert.deepEqual(await waitFor(count + 1), overhang, "undo removes both fins");
  await undo(context);
  assert.deepEqual(await waitFor(count), before, "undo removes the overhang");
  await capture("undone");
  assert.deepEqual(context.refused, []);
  assert.deepEqual(context.errors, []);
  console.log("PASS edited projection meshes, unpickable instances, rendered canvas and undo");
} finally {await browser.close(); await new Promise<void>(done => server.close(() => done()));}
