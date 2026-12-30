/** 🛬️ Drops a map file while the editor is still opening and reports every notice until the document is kept. Usage: node early-drop.mjs <origin> [delay ms after the editor frame shows] */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { launchBrowser } from "../site/tests/browser.mjs";
const [origin, delay = "0"] = process.argv.slice(2);
const { context, close } = await launchBrowser();
try {
  const page = await context.newPage(), logs = [];
  page.on("console", (message) => { if (["error", "warning"].includes(message.type())) logs.push(message.text().slice(0, 300)); });
  await page.goto(`${origin}/map/`);
  await page.waitForFunction(() => document.body.innerText.includes("semio · gis ·") && document.body.innerText.includes("Inspection") && document.querySelector("canvas") !== null, undefined, { timeout: 45000 });
  await page.waitForTimeout(Number(delay));
  await page.evaluate(() => { window.__seen = []; const start = performance.now(); setInterval(() => { const text = [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean).join(" | "); if (window.__seen.at(-1)?.[1] !== text) window.__seen.push([Math.round(performance.now() - start), text]); }, 50); });
  await page.evaluate(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../site/page/drop.js"), "utf8"));
  const kept = await page.getByText("Saved documents (1)", { exact: true }).waitFor({ timeout: 15000 }).then(() => true, () => false);
  console.log(JSON.stringify({ kept, seen: await page.evaluate(() => window.__seen), logs }, null, 1));
  await page.screenshot({ path: process.argv[4] ?? "/dev/null", type: "jpeg", quality: 60 });
} finally { await close(); }
