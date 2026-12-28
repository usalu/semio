/** 📐️ Judges the preview notice by geometry: at four window sizes, in both languages and both colour schemes, its box meets neither the bars, the tool rail (folded and open), the open side panels nor the canvas centre; it never takes the focus, closes on Escape only when focused and stays closed for its version. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [origin, out] = process.argv.slice(2);
if (!origin || !out) throw Error("usage: notice.mjs <origin> <out-folder>");
const repository = resolve(fileURLToPath(new URL(".", import.meta.url)), "../../../../../../../..");
const { chromium } = createRequire(resolve(repository, "package.json"))("playwright");
mkdirSync(out, { recursive: true });
const note = '[data-semio-preview]', obstacles = ['[data-slot="navbar"]', '[data-slot="footer"]', '[data-slot="utility-bar-overlay"]', '[data-slot="panel"]', '[data-slot="mode-dock-tab"]'];
const browser = await chromium.launch();
let failures = 0;
const fail = text => { failures++; console.log(`[notice] FAIL ${text}`); };
try {
  for (const [width, height, locale, colorScheme] of [[1600, 1000, "en-GB", "light"], [1280, 720, "de-DE", "dark"], [1024, 768, "en-GB", "dark"], [390, 844, "de-DE", "light"]]) {
    const size = `${width}x${height} ${locale.slice(0, 2)} ${colorScheme}`, context = await browser.newContext({ viewport: { width, height }, locale, colorScheme }), page = await context.newPage();
    await page.goto(origin);
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
    await page.locator(note).waitFor();
    await page.waitForTimeout(1500);
    const meets = async state => {
      await page.waitForTimeout(1000);
      const found = await page.evaluate(([note, obstacles]) => {
        const box = node => node.getBoundingClientRect(), mine = box(document.querySelector(note));
        const hit = other => other.width && other.height && mine.left < other.right - 1 && mine.right > other.left + 1 && mine.top < other.bottom - 1 && mine.bottom > other.top + 1;
        const met = obstacles.filter(selector => [...document.querySelectorAll(selector)].some(node => hit(box(node))));
        const canvas = document.querySelector('[data-surface-role="editor"]');
        const area = box(canvas), x = area.left + area.width / 2, y = area.top + area.height / 2;
        if (mine.left <= x && x <= mine.right && mine.top <= y && y <= mine.bottom) met.push("canvas centre");
        if (innerWidth >= 700 && mine.top < innerHeight * 0.5) met.push("upper half of the window");
        if (mine.left < -1 || mine.top < -1 || mine.right > innerWidth + 1 || mine.bottom > innerHeight + 1) met.push("outside the window");
        const open = ["panel", "utility-bar-overlay"].map(slot => `${slot} ${[...document.querySelectorAll(`[data-slot="${slot}"]`)].filter(node => box(node).height > 40).length}`);
        return { met, shown: getComputedStyle(document.querySelector(note)).visibility === "visible", box: [mine.left, mine.top, mine.width, mine.height].map(Math.round).join(","), open: open.join(", ") };
      }, [note, obstacles]);
      console.log(`[notice] ${size} ${state}: ${found.shown ? "" : "hidden "}box ${found.box}; tall: ${found.open}; meets ${found.met.join(" + ") || "nothing"}`);
      if (found.met.length && found.shown) fail(`${size} ${state} meets ${found.met.join(" + ")}`);
    };
    if (await page.evaluate(() => document.activeElement?.closest("[data-semio-preview]"))) fail(`${size} the notice took the focus`);
    await meets("start");
    const lightness = await page.locator(note).evaluate(node => { const context = document.createElement("canvas").getContext("2d"); context.fillStyle = getComputedStyle(node).backgroundColor; context.fillRect(0, 0, 1, 1); const [red, green, blue] = context.getImageData(0, 0, 1, 1).data; return (red + green + blue) / 765; });
    if (colorScheme === "dark" ? lightness > 0.35 : lightness < 0.65) fail(`${size} the notice is not ${colorScheme}: lightness ${lightness.toFixed(2)}`);
    await page.screenshot({ path: resolve(out, `notice-${width}.png`) });
    const rail = page.locator('[data-slot="utility-bar-overlay"] button').first();
    if (await rail.isVisible().catch(() => false)) { await rail.click({ timeout: 5000 }).catch(error => fail(`${size} the tool rail cannot be clicked: ${String(error).split("\n")[0]}`)); await meets("tool rail open"); }
    const alone = page.getByRole("button", { name: /^(Command|Befehl)/ }).first();
    if (width >= 700 && await alone.isVisible().catch(() => false)) { await alone.click(); await meets("Command panel alone"); await alone.click(); await page.waitForTimeout(1000); await meets("closed again"); if (!await page.locator(note).isVisible()) fail(`${size} the notice did not come back`); }
    for (const name of width < 700 ? [] : [/^(Inspection|Inspektion)/, /^(Artifact|Dokument)/]) {
      const toggle = page.getByRole("button", { name }).first();
      if (await toggle.isVisible().catch(() => false)) { await toggle.click(); await meets(`${await toggle.innerText().catch(() => "panel")} open`); }
      else fail(`${size} no panel toggle ${name}`);
    }
    const command = width < 700 ? null : page.getByRole("button", { name: /^(Command|Befehl)/ }).first();
    if (command && await command.isVisible().catch(() => false)) { await command.click(); await meets("all three panels open"); await command.click(); await page.waitForTimeout(1000); }
    else if (command) fail(`${size} no Command toggle`);
    if (width >= 700) {
      const area = await page.locator('[data-surface-role="editor"]').first().boundingBox(), middle = { x: area.x + area.width / 2, y: area.y + area.height / 2 };
      await page.mouse.click(middle.x, middle.y);
      await page.keyboard.press("r");
      await page.waitForTimeout(500);
      await page.mouse.move(middle.x - 120, middle.y - 80); await page.mouse.down(); await page.mouse.move(middle.x, middle.y + 20, { steps: 8 }); await page.mouse.up();
      await page.waitForTimeout(2000);
      await page.keyboard.press(process.platform === "darwin" ? "Meta+a" : "Control+a");
      await page.waitForTimeout(1500);
      const command = page.getByRole("button", { name: /^(Command|Befehl)/ }).first();
      await command.click();
      await meets("a selected shape, inspector tall, Command open");
      console.log(`[notice] ${size} tall panels: ${await page.evaluate(() => [...document.querySelectorAll('[data-slot="panel"]')].map(node => { const box = node.getBoundingClientRect(); return `${Math.round(box.left)},${Math.round(box.top)} ${Math.round(box.width)}x${Math.round(box.height)}`; }).join(" | "))}`);
    }
    const before = await page.locator(note).count();
    await page.keyboard.press("Escape");
    if (await page.locator(note).count() !== before) fail(`${size} Escape closed the notice without focus`);
    const details = page.locator(`${note} button[aria-expanded]`);
    await details.click();
    if (await page.evaluate(() => document.activeElement?.closest("[data-semio-preview]"))) fail(`${size} a click moved the focus into the notice`);
    console.log(`[notice] ${size} details: ${(await page.locator(note).innerText()).replace(/\s+/g, " ").slice(0, 110)}`);
    await page.screenshot({ path: resolve(out, `notice-${width}-details.png`) });
    const hidden = await page.locator(note).evaluate(node => node.scrollHeight - node.clientHeight);
    if (width >= 1280 && height >= 720 && hidden > 0) fail(`${size} the details need scrolling: ${hidden} px hidden`);
    await details.focus();
    await page.keyboard.press("Escape");
    if (await page.locator(note).count()) fail(`${size} Escape with focus did not close`);
    await page.reload();
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 90000 });
    await page.waitForTimeout(1500);
    if (await page.locator(note).count()) fail(`${size} the closed notice came back`);
    await context.close();
  }
} finally {
  await browser.close();
}
console.log(`[notice] ${failures ? `${failures} failures` : "pass"}`);
process.exitCode = failures ? 1 : 0;
