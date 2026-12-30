import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";

const folder = resolve(process.argv[2]!);
const fixture = resolve(process.argv[3]!);
const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite, closeStaticSite } = await import(host);
const { server, origin } = await serveStaticSite(folder);
try {
  const browser = await chromium.launch({ headless: true, channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
  try {
    const page = await browser.newPage({ locale: "en-US" });
    const notices: string[] = [];
    page.on("pageerror", error => notices.push(error.message));
    page.on("console", event => {
      if (event.type() === "error" || event.type() === "warning") notices.push(event.text());
    });
    const read = async (label: string) => {
      console.log(JSON.stringify({
        label,
        viewportCount: await page.locator(".semio-world-3d-host canvas").count(),
        text: (await page.locator("body").innerText()).slice(0, 3200),
        notices: notices.slice(-12),
      }));
    };
    await page.goto(origin, { waitUntil: "domcontentloaded" });
    await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90_000 });
    await read("shell");
    const dismiss = page.locator("[data-semio-preview] button[aria-label]");
    if (await dismiss.isVisible()) await dismiss.click();
    try {
      const [chooser] = await Promise.all([
        page.waitForEvent("filechooser", { timeout: 12_000 }),
        page.getByText("Open files", { exact: true }).click({ timeout: 12_000 }),
      ]);
      await chooser.setFiles(fixture);
      await page.locator(".semio-world-3d-host canvas").first().waitFor({ state: "visible", timeout: 25_000 });
    } catch (error) {
      console.log(JSON.stringify({ operationError: String(error).slice(0, 1300) }));
    }
    await read("after open");
  } finally {
    await browser.close();
  }
} finally {
  await closeStaticSite(server);
}
