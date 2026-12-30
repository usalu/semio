import { chromium } from "playwright";
import { join } from "node:path";
const url = process.env.REWRITING_RELEASE_URL ?? "http://127.0.0.1:60842";
const browser = await chromium.launch({ channel: process.env.PLAYWRIGHT_BROWSER_CHANNEL ?? "chrome" });
const context = await browser.newContext({ locale: "en-US", acceptDownloads: true });
const page = await context.newPage();
page.on("console", message => { if (["warning", "error"].includes(message.type())) console.log("console", message.type(), message.text()); });
page.on("pageerror", error => console.log("pageerror", error.stack));
console.log("browser", browser.version(), "locale en-US", "URL", url);
try {
  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.getByRole("button", { name: "Apply to graph", exact: true }).waitFor({ timeout: 120000 });
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("menuitem", { name: "Export Document", exact: true }).click()]);
  const file = join(import.meta.dir, "🗑️generated", download.suggestedFilename());
  await download.saveAs(file);
  console.log("export", download.suggestedFilename(), (await Bun.file(file).arrayBuffer()).byteLength);
  await page.getByRole("button", { name: "Add rule node", exact: true }).first().click();
  await page.getByRole("button", { name: /^n: any kind, node/ }).first().waitFor();
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const [chooser] = await Promise.all([page.waitForEvent("filechooser"), page.getByRole("menuitem", { name: "Import Document…", exact: true }).click()]);
  await chooser.setFiles(file);
  await page.getByRole("alert").first().waitFor({ timeout: 30000 }).catch(() => {});
  console.log("alerts", await page.getByRole("alert").allTextContents());
  console.log("statuses", (await page.getByRole("status").allTextContents()).filter(Boolean));
} finally { await context.close(); await browser.close(); }
