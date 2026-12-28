/** 🌗️ Judges the loading, progress and error boxes of the boot in light and dark: the box follows the system before the program's theme is known, and every text in it keeps a contrast of at least 4.5. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [origin, out] = process.argv.slice(2);
if (!origin || !out) throw Error("usage: panels.mjs <origin> <out-folder>");
const repository = resolve(fileURLToPath(new URL(".", import.meta.url)), "../../../../../../../..");
const { chromium } = createRequire(resolve(repository, "package.json"))("playwright");
mkdirSync(out, { recursive: true });
const states = {
  loading: context => context.route(/\.core-[^/]*\.wasm\.gz\.bin/, () => {}),
  failed: context => context.route(/\.core-[^/]*\.wasm\.gz\.bin/, route => route.abort()),
  unsupported: context => context.addInitScript(() => { delete WebAssembly.Suspending; }),
  stored: context => context.addInitScript(() => {
    localStorage.setItem("semio.os.config", JSON.stringify({ preferences: { "os.config.ui-preferences": JSON.stringify({ version: 1, events: [{ mutation: "setAppearance", appearance: matchMedia("(prefers-color-scheme: dark)").matches ? "light" : "dark" }] }) } }));
    delete WebAssembly.Suspending;
  }),
};
const browser = await chromium.launch();
let failures = 0;
try {
  for (const scheme of ["light", "dark"]) for (const [state, arrange] of Object.entries(states)) {
    const context = await browser.newContext({ colorScheme: scheme, locale: "en-GB", viewport: { width: 1280, height: 720 }, serviceWorkers: "block" }), page = await context.newPage();
    await arrange(context);
    await page.goto(origin, { waitUntil: "commit" });
    const panel = page.locator('body > div[role="region"]');
    await panel.waitFor({ timeout: 30000 });
    await page.waitForTimeout(1500);
    const found = await panel.evaluate(node => {
      const canvas = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true });
      const light = css => { canvas.clearRect(0, 0, 1, 1); canvas.fillStyle = css; canvas.fillRect(0, 0, 1, 1); return [...canvas.getImageData(0, 0, 1, 1).data].slice(0, 3).map(value => value / 255).map(value => value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4).reduce((sum, value, at) => sum + value * [0.2126, 0.7152, 0.0722][at], 0); };
      const ground = light(getComputedStyle(node).backgroundColor);
      const rows = [...node.querySelectorAll("span, button, a")].filter(child => child.textContent.trim()).map(child => { const ink = light(getComputedStyle(child).color), own = getComputedStyle(child).backgroundColor, base = own === "rgba(0, 0, 0, 0)" || own === "transparent" ? ground : light(own); return { text: child.textContent.trim().slice(0, 24), ratio: (Math.max(ink, base) + 0.05) / (Math.min(ink, base) + 0.05) }; });
      return { ground, rows };
    });
    const worst = found.rows.reduce((least, row) => row.ratio < least.ratio ? row : least, { ratio: 99, text: "-" });
    const dark = state === "stored" ? scheme === "light" : scheme === "dark";
    const good = found.rows.length > 0 && worst.ratio >= 4.5 && (dark ? found.ground < 0.2 : found.ground > 0.6);
    if (!good) failures++;
    console.log(`[panels] ${good ? "pass" : "FAIL"} ${scheme} ${state}: ${found.rows.length} texts, least contrast ${worst.ratio.toFixed(1)} ("${worst.text}"), box lightness ${found.ground.toFixed(2)}`);
    await page.screenshot({ path: resolve(out, `${scheme}-${state}.png`) });
    await context.close();
  }
} finally {
  await browser.close();
}
console.log(`[panels] ${failures ? `${failures} failures` : "pass"}`);
process.exitCode = failures ? 1 : 0;
