/** ↩️ A door clicked on a wall face in the 3D window, the model exported as glTF from there, then Mod+Z after one click on the 3D window's empty ground: is the door gone? Says what had the keyboard when Mod+Z was pressed. usage: BASE=url bun repro-undo-3d-1228.mjs <folder> [rounds] */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
import { readCameras, toPixel } from "./wall3d.mjs";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, rounds = "3"] = process.argv.slice(2), url = (process.env.BASE ?? "http://127.0.0.1:6345/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true });
await page.addInitScript(readCameras);
const driver = createDriver(page, url, out, "en"); page.setDefaultTimeout(10000);
const count = async () => Object.keys(JSON.parse((await driver.download("u.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString()).openings ?? {}).length;
const active = () => page.evaluate(() => { const e = document.activeElement; return `${e?.tagName} ${e?.id} ${e?.closest("[data-slot]")?.getAttribute("data-slot") ?? ""} in ${e?.closest('[data-surface-id]')?.getAttribute("data-surface-id") ?? "no surface"}`; });
const camera = async () => { const [x, y] = await driver.within("world", 0.5, 0.5); return page.evaluate(([x, y]) => { const c = [...document.querySelectorAll("canvas")].find((o) => { const b = o.getBoundingClientRect(); return o.semioCamera && b.left <= x && x <= b.right && b.top <= y && y <= b.bottom; }); const b = c.getBoundingClientRect(); return { ...c.semioCamera, box: { x: b.left, y: b.top, width: b.width, height: b.height } }; }, [x, y]); };
try {
  await driver.boot(); await driver.drawOuterWalls(); await driver.idle();
  const project = async (name) => { await driver.show("world"); const measure = page.locator('[id*="bim.measure.world.projection"]:visible').first(); if (!(await measure.count())) await driver.byId("framework.window.bimEditWorld.measures.unfold").click(); await measure.click(); await page.getByRole("option", { name, exact: true }).first().click(); await page.waitForTimeout(6000); };
  for (let round = 1; round <= Number(rounds); round += 1) {
    const key = round % 2 ? "d" : "n";
    await project("Perspective"); await driver.focus("world"); await driver.arm(key, "world"); const held = await camera(), at = toPixel(held, held.box, [4, -0.15, key === "d" ? 1 : 1.5]);
    await page.mouse.move(...at, { steps: 4 }); await page.waitForTimeout(500); await page.screenshot({ path: `${out}/undo-${round}-armed.png` }); await page.mouse.click(...at); await page.waitForTimeout(1800);
    const said = JSON.stringify(await page.locator('[data-slot="window-tool-step"], [role="alert"], [data-slot="window-tool-result"]').allInnerTexts()).slice(0, 300);
    await driver.idle(); await page.waitForTimeout(3000); await page.screenshot({ path: `${out}/undo-${round}-clicked.png` });
    const glb = await driver.download("u.glb", () => driver.action("world", "exportModel", { format: "glb" })), scene = JSON.parse(glb.subarray(20, 20 + glb.readUInt32LE(12)).toString());
    const made = scene.nodes.filter((node) => /^opening/.test(node.extras?.id ?? "")).length;
    console.log(`round ${round} ${key}: openings in the export ${made}; ${said}; notes ${JSON.stringify(driver.notes.splice(0))}`);
    if (made) { await driver.focus("world"); console.log("  keyboard on", await active()); await driver.undo(made); await page.waitForTimeout(3000); await page.screenshot({ path: `${out}/undo-${round}-undone.png` }); } else {
      const stored = async () => JSON.stringify(Object.values(JSON.parse((await driver.download("u.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString()).openings ?? {}).map((one) => one.name));
      const again = async () => { const bytes = await driver.download("u2.glb", () => driver.action("world", "exportModel", { format: "glb" })); return JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString()).nodes.filter((node) => /^opening/.test(node.extras?.id ?? "")).map((node) => node.extras.kind); };
      console.log(`  model (JSON) holds ${await stored()}`); await page.waitForTimeout(10000); console.log(`  glTF exported again 10 s later holds ${JSON.stringify(await again())}, model ${await stored()}`);
      break;
    }
  }
} catch (error) { console.log(`stopped: ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/undo-stopped.png` }); }
await browser.close();
