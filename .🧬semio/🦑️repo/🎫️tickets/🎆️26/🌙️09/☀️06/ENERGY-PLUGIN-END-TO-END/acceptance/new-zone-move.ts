/** 🧭️ Replays a move of a newly created zone against a staged site. */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready, until} from "./lib.ts";
import {add, apart, camera, command, control, families, host, listed, mean, pick, preview, project, undo, unproject, type V} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const failed = {count: 0}, context = siteContext(page, url + "?plugin=energy", work!, "new-zone-move", failed);
try {
  await page.goto(context.url); await ready(context); await page.waitForTimeout(5000);
  const family = (name: string) => families().find(entry => entry.family === name)!;
  const zones = () => listed(context, family("zones")), surfaces = () => listed(context, family("surfaces"));
  const oldZones = await zones(), oldFaces = await surfaces();
  if (process.argv[4] === "pointer") {
    await until(async () => { const box = await host(context).boundingBox(), cam = await camera(context); const points = ([[10,0,0],[13,3,0]] as V[]).map(point => project(cam, box, point)); if (points.every(p => p[0] > box.x + 40 && p[0] < box.x + box.width - 40 && p[1] > box.y + 40 && p[1] < box.y + box.height - 40)) return true; await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.mouse.wheel(0, 240); await page.waitForTimeout(600); return null; }, 20000, 100);
    await host(context).evaluate((element: HTMLElement) => {element.tabIndex = -1; element.focus();}); await page.keyboard.press("z"); await page.waitForTimeout(800);
    const box = await host(context).boundingBox(), cam = await camera(context), from = project(cam, box, [10,0,0]), to = project(cam, box, [13,3,0]);
    await page.mouse.move(...from); await page.mouse.down(); await page.waitForTimeout(400); await page.mouse.move(...to, {steps: 8}); await page.waitForTimeout(600); await page.mouse.up();
  } else context.check("draw command", await command(context, "draw-zone", {x:"10", y:"0", width:"3", depth:"3", height:"3", name:"Move probe"}));
  const zone = await until(async () => (await zones()).find(row => !oldZones.some(old => old.id === row.id)) ?? null, 20000, 200);
  const faces = await until(async () => { const rows = (await surfaces()).filter(row => !oldFaces.some(old => old.id === row.id)); return rows.length === 6 ? rows : null; }, 20000, 200);
  if (!zone || !faces) throw new Error("new zone and six surfaces did not materialize");
  const wall = faces.value.find(row => /wall/iu.test(row.text))!, roof = faces.value.find(row => /roof/iu.test(row.text))!;
  let windowId: string | undefined;
  if (process.argv.includes("--glazed")) {
    const windows = () => listed(context, family("fenestrations"));
    const before = new Set((await windows()).map(row => row.key));
    if (!await pick(context, wall.key) || !await command(context, "add-window", {width: "1", height: "1", sill: "0.8"})) throw new Error("could not add a window");
    const created = await until(async () => (await windows()).find(row => !before.has(row.key)), 20000, 200);
    if (!created) throw new Error("the new window did not materialize");
    windowId = created.value!.key;
  }
  const outline = async (id: string): Promise<V[]> => {
    const result = await until(async () => {
      if (!await pick(context, id)) return null;
      const input = await control(context, "surface.vertices.input");
      if (!input) return null;
      const ring = (await input.inputValue()).split(";").map((point: string) => point.split(",").map(Number) as V);
      return ring.length >= 3 && ring.every(point => point.length === 3 && point.every(Number.isFinite)) ? ring : null;
    }, 20000, 300);
    if (!result) throw new Error(`the polygon of surface ${id} is unavailable`);
    return result.value;
  };
  const aperture = async (): Promise<V | undefined> => {
    if (windowId === undefined) return undefined;
    if (!await pick(context, windowId)) throw new Error("the window could not be selected");
    const point = [];
    for (const axis of ["x", "y", "z"]) {
      const field = await control(context, `fenestration.vertex.0.${axis}.input`);
      if (!field) throw new Error(`the window's ${axis} coordinate is unavailable`);
      point.push(Number(await field.inputValue()));
    }
    if (!point.every(Number.isFinite)) throw new Error("the window has a nonfinite coordinate");
    return point as V;
  };
  const beforeWindow = await aperture(), before = await outline(wall.key), roofRing = await outline(roof.key);
  await until(async () => {const box = await host(context).boundingBox(), p = project(await camera(context), box, mean(roofRing)); if (p[0] > box.x + 40 && p[0] < box.x + box.width - 40 && p[1] > box.y + 40 && p[1] < box.y + box.height - 40) return true; await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await page.mouse.wheel(0, 240); await page.waitForTimeout(600); return null;}, 20000, 100);
  await pick(context, zone.value.key); await host(context).evaluate((element: HTMLElement) => {element.tabIndex = -1; element.focus();}); await page.keyboard.press("v"); await page.waitForTimeout(800);
  const cam = await camera(context), box = await host(context).boundingBox(), press = project(cam, box, mean(roofRing));
  const ground = unproject(cam, box, press, Math.min(...before.map(point => point[2]))), target = project(cam, box, add(ground, [1,-2,0]));
  await page.mouse.move(...press); await page.mouse.down(); await page.waitForTimeout(400); await page.mouse.move(...target, {steps: 8}); await page.waitForTimeout(600);
  const marks = await preview(context);
  console.log("PREVIEW", JSON.stringify({segments: marks.filter(mark => mark.kind === "segment").length, colours: [...new Set(marks.map(mark => mark.tone))]}));
  const stopNotices = await page.evaluateHandle(() => {
    const seen = new Map<string, {text: string; code: string | null}>();
    const scan = () => document.querySelectorAll("[data-semio-transient-notice]").forEach(node => {
      const text = node.textContent?.trim();
      if (text) seen.set(text, {text, code: node.getAttribute("data-notice-code")});
    });
    const observer = new MutationObserver(scan);
    observer.observe(document.body, {subtree: true, childList: true, characterData: true});
    return () => { observer.disconnect(); return [...seen.values()]; };
  });
  await page.mouse.up();
  await page.waitForTimeout(2500);
  const notices = await stopNotices.evaluate(take => take());
  await stopNotices.dispose();
  if (notices.length) console.log("COMMIT NOTICES", JSON.stringify(notices).slice(0, 600));
  context.check("commit notices contain human-readable text", notices.every(notice => !notice.text.includes("[object Object]")));
  const after = await outline(wall.key), delta = after[0]!.map((value, i) => value - before[0]![i]!);
  console.log("RINGS", JSON.stringify({before, after, delta, errors: context.errors}));
  const displacement: V = [1, -2, 0];
  const moved = context.check("zone moved by expected delta", before.length === after.length && before.every((point, index) => apart(add(point, displacement), after[index]!) < 0.1));
  if (beforeWindow) {
    const afterWindow = (await aperture())!;
    context.check("window moved with the host", apart(add(beforeWindow, displacement), afterWindow) < 0.1, JSON.stringify({before: beforeWindow, after: afterWindow}));
    if (moved) {
      await undo(context);
      const restored = await outline(wall.key), restoredWindow = (await aperture())!;
      context.check("one undo restores host and window", before.length === restored.length && before.every((point, index) => apart(point, restored[index]!) < 0.001) && apart(beforeWindow, restoredWindow) < 0.001);
    }
  }
} finally { await browser.close(); server.close(); }
process.exit(failed.count ? 1 : 0);
