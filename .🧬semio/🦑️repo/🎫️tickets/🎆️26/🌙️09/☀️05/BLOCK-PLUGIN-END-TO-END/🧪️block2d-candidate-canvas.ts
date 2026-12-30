/** 🖱️ Probes the block 2D board of a served build with a real mouse: marquee, handle size with and without a selection, pointer type.
 *
 * Run: `node 🧪️block2d-candidate-canvas.ts <base URL> <screenshot folder>`
 */
import { join } from "node:path";
import { chromium } from "playwright";

const [base, shots] = process.argv.slice(2) as [string, string];
const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors: string[] = [];
page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
await page.goto(new URL("block2d", base).href);
await page.waitForSelector("[data-semio-os-ready]", { timeout: 120_000, state: "attached" });
await page.locator("[data-surface-id] canvas").first().waitFor({ timeout: 60_000 });
await page.waitForTimeout(5000);
await page.screenshot({ path: join(shots, "0-open.png") });
await page.evaluate(() => {
  (window as unknown as { seen: unknown[] }).seen = [];
  for (const type of ["pointerdown", "pointermove", "pointerup"]) window.addEventListener(type, event => { const pointer = event as PointerEvent; (window as unknown as { seen: unknown[] }).seen.push([type, pointer.pointerType, pointer.button, Math.round(pointer.clientX), Math.round(pointer.clientY), (pointer.target as HTMLElement).tagName]); }, true);
});
const [from, to] = [[Number(process.env.X0 ?? 340), Number(process.env.Y0 ?? 80)], [Number(process.env.X1 ?? 560), Number(process.env.Y1 ?? 330)]] as const;
await page.mouse.move(from[0]!, from[1]!);
await page.mouse.down();
for (let step = 1; step <= 10; step++) await page.mouse.move(from[0]! + ((to[0]! - from[0]!) * step) / 10, from[1]! + ((to[1]! - from[1]!) * step) / 10);
await page.waitForTimeout(400);
await page.screenshot({ path: join(shots, "1-dragging.png") });
await page.mouse.up();
await page.waitForTimeout(2000);
await page.screenshot({ path: join(shots, "2-released.png") });
const seen = await page.evaluate(() => (window as unknown as { seen: unknown[][] }).seen);
console.log(JSON.stringify([seen[0], seen.at(-1)]), seen.length);
console.log(JSON.stringify(await page.evaluate(() => [...document.querySelectorAll("[data-surface-id]")].map(node => ({ id: node.getAttribute("data-surface-id"), box: node.getBoundingClientRect().toJSON(), attributes: [...node.attributes].map(attribute => attribute.name) })))));
console.log(errors.slice(0, 5));
await browser.close();
