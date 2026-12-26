import { open, sleep, S } from "./lp-run.mjs";
const only = process.argv[2]?.split(",");
const rects = (page, pictured) => page.evaluate((pictured) => [...document.querySelectorAll(".semio-world-3d-host")].filter((h) => Boolean(h.closest("[data-semio-last-picture]")) === pictured).map((h) => { const r = h.getBoundingClientRect(); return [(h.dataset.windowInstanceId ?? "").replace("cad-play-", ""), Math.round(r.x), Math.round(r.y), Math.round(r.width), Math.round(r.height)]; }).filter((r) => r[3] > 0).sort(), pictured);
const tab = (page, id, slot = "") => page.locator(`[data-slot="mode-dock-tab"][data-window-id="cad-play-${id}"]${slot ? ` [data-slot="${slot}"]` : ""}`).first();
const drag = async (page, from, to) => { await page.mouse.move(...from); await page.mouse.down(); await page.mouse.move(from[0] + 20, from[1] + 20, { steps: 4 }); await page.mouse.move(...to, { steps: 12 }); await sleep(300); await page.mouse.up(); };
const centre = async (locator) => { const b = await locator.boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
const cases = {
  default: async () => {},
  closed: async (page) => { await tab(page, "energy", "mode-dock-tab-close").click(); },
  maximised: async (page) => { await tab(page, "building", "mode-dock-tab-focus").click(); },
  resized: async (page) => { await drag(page, [700, 250], [900, 250]); },
  stacked: async (page) => { await drag(page, await centre(tab(page, "energy")), await centre(tab(page, "shape"))); },
  moved: async (page) => { await drag(page, await centre(tab(page, "energy")), [40, 640]); },
  reset: async (page) => { await tab(page, "energy", "mode-dock-tab-close").click(); await sleep(1500); await page.getByText("View", { exact: true }).first().click(); await sleep(500); await page.getByText("Reset panels", { exact: true }).first().click(); },
  smaller: async () => {},
};
for (const [name, arrange] of Object.entries(cases)) {
  if (only && !only.includes(name)) continue;
  const s = await open(`layout-${name}`, null);
  const { page } = s;
  try {
    await page.goto(s.url); await s.loaded(10); await s.kept(); await sleep(2000);
    await arrange(page); await sleep(11000);
    const left = await rects(page, false);
    if (name === "smaller") await page.setViewportSize({ width: 1100, height: 700 });
    await page.goto("about:blank"); await page.goto(s.url);
    const shown = await page.waitForSelector("[data-semio-last-picture] .semio-world-3d-host[data-instances-json]", { timeout: 6000 }).then(() => true, () => false);
    await sleep(700);
    const picture = shown ? await rects(page, true) : null;
    if (shown) await page.screenshot({ path: `${S}/lp-layout-${name}-picture.png` });
    await s.loaded(10); await sleep(3000);
    const real = await rects(page, false);
    await page.screenshot({ path: `${S}/lp-layout-${name}-real.png` });
    const stored = await page.evaluate(() => Object.keys(localStorage).filter((k) => k.startsWith("semio.window-layout")).length);
    console.log(`${name}: picture ${shown ? (JSON.stringify(picture) === JSON.stringify(real) ? "equals editor" : "DIFFERS") : "not shown"} | editor after reload ${name === "smaller" ? "(1100x700)" : JSON.stringify(real) === JSON.stringify(left) ? "equals what was left" : "differs from what was left"} | windows ${real.length} | kept layouts ${stored}`);
    if (shown && JSON.stringify(picture) !== JSON.stringify(real)) console.log("  picture", JSON.stringify(picture), "\n  real   ", JSON.stringify(real));
    if (JSON.stringify(real) !== JSON.stringify(left) && name !== "smaller") console.log("  left", JSON.stringify(left), "\n  real", JSON.stringify(real));
    const errors = s.logs.filter((l) => /pageerror|last picture/.test(l)); if (errors.length) console.log("  errors", errors.slice(0, 3));
  } catch (error) {
    console.log(`${name}: NOT POSSIBLE ${error.message.split("\n")[0]}`);
  }
  await s.context.close();
}
