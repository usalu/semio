/** 🚪️ Which steps make the glTF export lose an opening: each case in a fresh empty project with four walls, openings placed by a click on the south wall face in 3D. usage: BASE=url bun repro-gltf-1228.mjs <folder> <cases: a,b,c,d,e> */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
import { readCameras, toPixel } from "./wall3d.mjs";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, cases = "a,b,c,d,e"] = process.argv.slice(2), url = (process.env.BASE ?? "http://127.0.0.1:6345/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (const name of cases.split(",")) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true });
  await context.addInitScript(readCameras);
  const page = await context.newPage(), driver = createDriver(page, url, out, "en"); page.setDefaultTimeout(10000);
  const say = (text) => console.log(`${name}: ${text}`);
  const json = async () => JSON.parse((await driver.download(`${name}.json`, () => driver.action("plan", "exportModel", { format: "json" }))).toString());
  const stored = async () => Object.entries((await json()).openings ?? {}).map(([id, one]) => `${id}=${Object.keys(one.kind)[0]}@${Math.round(one.offset * 100) / 100}`).join(" ");
  const gltf = async (label) => {
    const bytes = await driver.download(`${name}-${label}.glb`, () => driver.action("world", "exportModel", { format: "glb" })), nodes = JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString()).nodes;
    const kinds = {}; for (const node of nodes) if (node.extras?.kind) kinds[node.extras.kind] = (kinds[node.extras.kind] ?? 0) + 1;
    return `glTF kinds ${JSON.stringify(kinds)}, opening ids ${JSON.stringify(nodes.filter((node) => /open|door|window/.test(`${node.extras?.id} ${node.name ?? ""}`)).map((node) => `${node.extras?.id ?? node.name}:${node.extras?.kind}`))}`;
  };
  const place = async (key) => { await driver.focus("world"); await driver.arm(key, "world"); await click(key); await driver.idle(); await page.waitForTimeout(3000); };
  const click = async (key) => {
    const [x, y] = await driver.within("world", 0.5, 0.5);
    const held = await page.evaluate(([x, y]) => { const c = [...document.querySelectorAll("canvas")].find((o) => { const b = o.getBoundingClientRect(); return o.semioCamera && b.left <= x && x <= b.right && b.top <= y && y <= b.bottom; }); const b = c.getBoundingClientRect(); return { ...c.semioCamera, box: { x: b.left, y: b.top, width: b.width, height: b.height } }; }, [x, y]);
    const at = toPixel(held, held.box, [4, -0.15, key === "d" ? 1 : 1.5]);
    await page.mouse.move(...at, { steps: 4 }); await page.waitForTimeout(500); await page.mouse.click(...at); await page.waitForTimeout(1800);
  };
  const undo = async () => { await driver.focus("world"); await driver.undo(1); await page.waitForTimeout(3000); };
  const failing = async () => { await place("d"); say(`door: model ${await stored()}; ${await gltf("door")}`); await undo(); await place("n"); };
  try {
    await driver.boot(); await driver.drawOuterWalls(); await driver.idle();
    if (name === "a") await place("n");
    if (name === "b") { await place("d"); await undo(); await place("n"); }
    if (name === "c") { await place("d"); say(`door: ${await gltf("door")}`); await driver.focus("world"); await driver.press("v"); await click("d", 1); await page.waitForTimeout(1500); await driver.press("Delete"); await page.waitForTimeout(3000); say(`after Delete: model [${await stored()}]`); await place("n"); }
    if (name === "d" || name === "e") await failing();
    say(`model [${await stored()}]`); say(await gltf("window"));
    if (name === "d") { const text = (await driver.download("d.ifc", () => driver.action("plan", "exportModel", { format: "ifc4" }))).toString(); say(`IFC4: IFCWINDOW ${text.match(/=\s*IFCWINDOW\(/g)?.length ?? 0}, IFCDOOR ${text.match(/=\s*IFCDOOR\(/g)?.length ?? 0}, IFCOPENINGELEMENT ${text.match(/=\s*IFCOPENINGELEMENT\(/g)?.length ?? 0}`); }
    if (name === "e") { await driver.focus("plan"); await page.mouse.click(...driver.at(5, 6)); await page.waitForTimeout(1500); await driver.press("e"); await driver.enter("0, 0"); await driver.enter("0, 1"); await driver.idle(); await page.waitForTimeout(4000); const model = await json(); say(`after typed move: wall ys ${JSON.stringify(Object.values(model.walls).map((wall) => [wall.axis.Line.start.y, wall.axis.Line.end.y]))}; ${await gltf("moved")}`); }
    await page.screenshot({ path: `${out}/${name}.png` });
  } catch (error) { say(`stopped: ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/${name}-stopped.png` }); }
  await context.close();
}
await browser.close();
