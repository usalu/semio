/** 📱️ Uses both apps on a phone-sized screen with real touch events: tap, pinch, drag. Usage: node touch.mjs <origin> [screenshot folder] */
import { launchBrowser } from "./browser.mjs";
const [origin, shots] = process.argv.slice(2);
const { context, close } = await launchBrowser();
let failed = 0;
const check = (name, passed, seen = "") => { console.log(passed ? "ok  " : "FAIL", name, passed ? "" : String(seen).slice(0, 300)); if (!passed) failed++; };
try {
  for (const kind of ["map", "terrain"]) {
    const page = await context.newPage(), problems = [];
    page.on("pageerror", (error) => problems.push(error.message));
    const device = await context.newCDPSession(page);
    await page.setViewportSize({ width: 390, height: 844 });
    await device.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
    const touch = async (...frames) => {
      for (const [index, points] of frames.entries()) {
        await device.send("Input.dispatchTouchEvent", { type: index === 0 ? "touchStart" : "touchMove", touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
        await page.waitForTimeout(30);
      }
      await device.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    };
    const shot = async (name) => { if (shots) await page.screenshot({ path: `${shots}/touch-${kind}-${name}.jpg`, type: "jpeg", quality: 60 }); };
    const camera = async () => {
      if (kind === "map") {
        const bar = page.locator("[data-map-scale-bar]");
        await bar.waitFor({ state: "visible", timeout: 15000 });
        return bar.evaluate((node) => ({ text: node.textContent.trim(), width: node.lastElementChild?.getBoundingClientRect().width }));
      }
      const viewport = page.locator('[aria-label="Terrain view"][data-viewport-camera-json]');
      await viewport.waitFor({ state: "visible", timeout: 15000 });
      return JSON.parse(await viewport.getAttribute("data-viewport-camera-json"));
    };
    const distance = ({ position, target }) => Math.hypot(...position.map((value, index) => value - target[index]));
    const mapPoint = async () => {
      const point = await page.evaluate(() => {
        const canvas = document.querySelector('[data-surface-id="gis2d.play.composite"] canvas[role="application"]');
        const bounds = canvas?.getBoundingClientRect();
        if (!bounds) return null;
        const x = Math.round(bounds.left + bounds.width / 2), y = Math.round(bounds.top + bounds.height / 2);
        const hit = document.elementFromPoint(x, y), surface = canvas.closest('[data-surface-id="gis2d.play.composite"]');
        return { x, y, hittable: !!hit && !!surface?.contains(hit), hit: hit?.outerHTML.slice(0, 300) };
      });
      if (!point?.hittable) throw Error(`Map sample point is obstructed: ${JSON.stringify(point)}`);
      return point;
    };
    const mapCoordinate = async ({ x, y }) => {
      await device.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: x - 5, y });
      await device.send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
      const readout = page.locator("[data-map-pointer-readout]");
      await readout.waitFor({ state: "visible", timeout: 8000 });
      await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      const value = (await readout.textContent())?.trim();
      if (!value) throw Error(`Map pointer readout is empty at ${x}, ${y}`);
      return value;
    };
    await page.goto(`${origin}/${kind}/`);
    await page.waitForFunction(() => document.querySelector("canvas") && !document.querySelector("[data-editor-cover]"), null, { timeout: 60000 });
    await page.waitForTimeout(4000);
    await shot("open");
    check(`${kind}: nothing wider than the screen`, await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), await page.evaluate(() => document.documentElement.scrollWidth));
    let before = await camera();
    await touch(...Array.from({ length: 10 }, (_, step) => [[195 - 20 - step * 8, 400], [195 + 20 + step * 8, 400]]));
    await page.waitForTimeout(1500);
    let after = await camera();
    const zoomed = kind === "map" ? JSON.stringify(before) !== JSON.stringify(after) : distance(before) !== distance(after) || before.zoom !== after.zoom;
    check(`${kind}: two fingers zoom`, zoomed, JSON.stringify({ before, after }));
    await shot("pinched");
    before = after;
    const point = kind === "map" ? await mapPoint() : null;
    const coordinate = point ? await mapCoordinate(point) : null;
    await touch(...Array.from({ length: 10 }, (_, step) => [[120 + step * 8, 380 + step * 6], [200 + step * 8, 380 + step * 6]]));
    await page.waitForTimeout(1500);
    if (kind === "terrain") {
      after = await camera();
      check("terrain: two fingers pan", JSON.stringify(before.target) !== JSON.stringify(after.target), JSON.stringify({ before, after }));
    } else {
      const moved = await mapCoordinate(point);
      check("map: two fingers pan", coordinate !== moved, JSON.stringify({ point, before: coordinate, after: moved }));
    }
    await shot("moved");
    const menuButton = page.getByRole("button", { name: "Menu", exact: true });
    await menuButton.waitFor({ state: "visible", timeout: 8000 });
    const center = await menuButton.evaluate((button) => {
      const bounds = button.getBoundingClientRect();
      const x = bounds.left + bounds.width / 2;
      const y = bounds.top + bounds.height / 2;
      return { x, y, hittable: button.contains(document.elementFromPoint(x, y)) };
    });
    check(`${kind}: the named menu button receives touch at its center`, center.hittable, JSON.stringify(center));
    if (center.hittable) {
      await touch([[center.x, center.y]]);
      const menu = page.getByRole("menu", { name: "Menu", exact: true });
      await menu.waitFor({ state: "visible", timeout: 8000 });
      check(`${kind}: a tap opens the menu`, await menuButton.getAttribute("aria-expanded") === "true");
      await shot("tapped");
      await touch([[365, 780]]);
      await menu.waitFor({ state: "hidden", timeout: 8000 });
      check(`${kind}: a tap outside closes the menu`, await menuButton.getAttribute("aria-expanded") === "false");
    }
    check(`${kind}: no page errors`, problems.length === 0, problems);
    await page.close();
  }
} catch (error) { check("script", false, error); } finally { await close(); }
process.exit(failed ? 1 : 0);
