/** ✏️ Acceptance of the finished site as a visitor meets it, in the installed Chrome (the service worker keeps the documents): the example, a wall, a door, a reload, undo after the
 * reload, export and import of an IFC file, in English and German, with no console error and no failed request. usage from the repository root: bun work.mjs <url> <folder> [en,de]; exit 1 names every failed check. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
import { chooseBim, openFile, openWith } from "../bim-acceptance-gaps.ts";

const [url, out, languages = "en,de"] = process.argv.slice(2);
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
let failures = 0;
for (const language of languages.split(",")) {
  const folder = join(out, language); mkdirSync(folder, { recursive: true });
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB", acceptDownloads: true });
  const page = await context.newPage(), errors = [], refused = [];
  page.setDefaultTimeout(15000);
  page.on("pageerror", (error) => errors.push(String(error).slice(0, 160)));
  page.on("console", (line) => line.type() === "error" && errors.push(line.text().slice(0, 160)));
  context.on("response", (reply) => reply.status() >= 400 && refused.push(`${reply.status()} ${decodeURI(new URL(reply.url()).pathname).slice(-60)}`));
  const driver = createDriver(page, url, folder, language);
  /** 🧯️ A check that fails after the component panicked says so: the cause is the stopped component, not the step. */
  const stopped = () => errors.some((line) => /semio-plugin panic|actor-poll\.terminal|guest of actor .* is dead|UnsupportedOwner|InvariantViolated/u.test(line));
  const check = (name, holds, detail = "") => { if (!holds) failures += 1; console.log(`${language} ${holds ? "ok" : "FAILED"} ${name}${!holds && stopped() ? " (component stopped)" : ""}${detail ? ` ${detail}` : ""}`); };
  const walls = (counts) => counts.wall ?? 0, doors = (counts) => counts.opening ?? 0;
  const ready = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await page.waitForTimeout(8000); await driver.show("plan"); };
  const step = async (name, run) => { try { await run(); } catch (error) { check(name, false, String(error.message).split("\n")[0].slice(0, 200)); await page.screenshot({ path: join(folder, `${name}-failed.png`) }).catch(() => {}); } };
  const changed = async (before, after) => page.evaluate(async ([first, second]) => {
    const pixels = async (data) => { const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob()); const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d"); canvas.drawImage(image, 0, 0); return canvas.getImageData(0, 0, image.width, image.height); };
    const [a, b] = [await pixels(first), await pixels(second)];
    let left = 1e9, top = 1e9, right = -1, bottom = -1;
    for (let y = Math.floor(b.height * 0.12); y < b.height * 0.92; y += 1) for (let x = 4; x < b.width - 4; x += 1) {
      const i = (y * b.width + x) * 4;
      if (Math.abs(b.data[i] - a.data[i]) + Math.abs(b.data[i + 1] - a.data[i + 1]) + Math.abs(b.data[i + 2] - a.data[i + 2]) >= 96) { left = Math.min(left, x); right = Math.max(right, x); top = Math.min(top, y); bottom = Math.max(bottom, y); }
    }
    return right < 0 ? null : [(left + right) / 2 / b.width, (top + bottom) / 2 / b.height];
  }, [before.toString("base64"), after.toString("base64")]);
  let start = {}, drawn = {};
  const unreadable = new Set();
  /** 🔤️ Text a person would read that is no text: an object, a missing value or a bare translation key, in content, placeholders, names and titles. */
  const scan = async (where) => {
    const found = await page.evaluate(() => {
      const bad = /\[object \w+\]|(^|[\s:(])(undefined|NaN)($|[\s).,%:])|\{\{?\w+\}?\}|\b(?:os|ui|bim|shell|framework|playground)\.[a-z][\w-]*(?:\.[\w-]+)+\b/u, hits = new Set();
      for (const element of document.querySelectorAll("body *")) {
        if (element.getClientRects().length === 0 || element.closest("canvas, script, style")) continue;
        const own = [...element.childNodes].filter((child) => child.nodeType === 3).map((child) => child.textContent ?? "").join("").trim();
        for (const [kind, text] of [["text", own], ...["placeholder", "aria-label", "title", "aria-description"].map((name) => [name, element.getAttribute(name) ?? ""])]) if (bad.test(text)) hits.add(`${kind}: ${text.slice(0, 70)}`);
      }
      return [...hits];
    });
    for (const hit of found) unreadable.add(`${hit} (${where})`);
  };
  /** 🗂️ Every panel tab and every menu of the menu bar, opened once. */
  const everywhere = async () => {
    await scan("windows");
    const tabs = page.locator('[data-slot="panel-tab-button"]');
    for (let index = 0; index < Math.min(await tabs.count(), 24); index += 1) {
      const tab = tabs.nth(index), name = (await tab.innerText().catch(() => "")).trim();
      if (await tab.click({ timeout: 2000 }).then(() => true, () => false)) { await page.waitForTimeout(500); await scan(`panel ${name}`); }
    }
    for (const menu of ["file", "edit", "view", "create", "tools", "actions", "window", "help"]) {
      if (await page.locator(`[id="ui.menuBar.${menu}"]`).first().click({ timeout: 2000 }).then(() => true, () => false)) { await page.waitForTimeout(400); await scan(`menu ${menu}`); await page.keyboard.press("Escape"); }
    }
  };
  await step("example", async () => {
    await page.goto(url); await ready(); start = await driver.counts();
    check("example", walls(start) > 0, JSON.stringify(start));
  });
  await step("wall-and-door", async () => {
    await driver.idle(); await driver.makeRoom();
    const before = await driver.picture("plan");
    await driver.arm("w"); await driver.enter("0, -3"); await driver.enter("4<0"); await driver.idle(); await page.waitForTimeout(1500);
    const middle = await changed(before, await driver.picture("plan"));
    check("wall", walls(await driver.counts()) === walls(start) + 1);
    if (!middle) throw new Error("the new wall is not on screen");
    await driver.arm("d"); const spot = await driver.within("plan", ...middle);
    await page.mouse.move(...spot, { steps: 6 }); await page.waitForTimeout(500); await page.mouse.click(...spot); await page.waitForTimeout(1500); await driver.idle();
    drawn = await driver.counts(); check("door", doors(drawn) === doors(start) + 1, JSON.stringify(drawn));
    await page.screenshot({ path: join(folder, "drawn.png") });
  });
  await step("reload", async () => {
    await page.waitForTimeout(5000); await page.reload(); await ready();
    const again = await driver.counts();
    check("reload", walls(again) === walls(drawn) && doors(again) === doors(drawn), JSON.stringify(again));
    await page.screenshot({ path: join(folder, "reloaded.png") });
  });
  await step("undo-after-reload", async () => {
    await driver.idle(); await driver.undo(1);
    const undone = await driver.counts(); check("undo-after-reload", doors(undone) === doors(drawn) - 1, JSON.stringify(undone));
    await driver.press("ControlOrMeta+Shift+z"); await page.waitForTimeout(2000);
    const redone = await driver.counts(); check("redo", doors(undone) === doors(drawn) - 1 && doors(redone) === doors(drawn), `after undo ${doors(undone)}, after redo ${doors(redone)}, drawn ${doors(drawn)}`);
  });
  await step("export-import", async () => {
    const before = await driver.counts();
    const problems = await page.evaluate(() => document.body.innerText.match(/(Errors|Fehler): \d+[^\n]*/)?.[0] ?? "no errors shown");
    console.log(`${language} before export: ${problems}`);
    const file = await driver.download("house.ifc", () => driver.action("plan", "exportModel", { format: "ifc4" }));
    check("export", file.subarray(0, 12).toString() === "ISO-10303-21", `${file.length} bytes`);
    await openFile(driver, join(folder, "house.ifc"));
    const dialog = openWith(driver);
    if (await dialog.waitFor({ state: "visible", timeout: 12000 }).then(() => true, () => false)) { await chooseBim(driver, dialog); await dialog.waitFor({ state: "hidden", timeout: 15000 }); }
    await page.waitForTimeout(12000); await driver.show("plan");
    const read = await driver.counts(); check("import", walls(read) === walls(before) && doors(read) === doors(before), JSON.stringify(read));
    await page.screenshot({ path: join(folder, "imported.png") });
  });
  await step("labels", async () => { await driver.idle(); await everywhere(); check("labels", unreadable.size === 0, JSON.stringify([...unreadable].slice(0, 12))); });
  check("console", errors.length === 0, JSON.stringify([...new Set(errors)].slice(0, 4)));
  check("requests", refused.length === 0, JSON.stringify([...new Set(refused)].slice(0, 4)));
  await context.close();
}
await browser.close();
process.exit(failures ? 1 : 0);
