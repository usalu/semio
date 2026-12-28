import { realpath } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";

const root = await realpath(process.argv[2]!);
ensureRepositoryBrowserPathV1(process.cwd(), process.env);
const { chromium } = await import("playwright");
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(request) {
    const path = resolve(root, "." + decodeURIComponent(new URL(request.url).pathname === "/" ? "/index.html" : new URL(request.url).pathname));
    const file = await realpath(path).catch(() => undefined);
    return file?.startsWith(root + sep) ? new Response(Bun.file(file)) : new Response(null, { status: 404 });
  },
});
try {
  const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
  try {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    page.on("pageerror", error => console.error("page error", error.message));
    page.on("response", response => { if (!response.ok()) console.error("HTTP", response.status(), response.url()); });
    await page.goto(server.url.href, { waitUntil: "domcontentloaded" });
    await page.locator("html[data-semio-os-ready],html[data-semio-os-error]").waitFor({ timeout: 60_000 });
    await page.getByRole("tabpanel", { name: "Workpiece", exact: true }).waitFor({ timeout: 60_000 });
    await page.getByText(/Opening example Demo/u).first().waitFor({ state: "hidden", timeout: 60_000 });
    const focus = await page.locator("#root").ariaSnapshot();
    console.log("mobile accessibility " + focus.slice(0, 11000));
    await page.getByRole("button", { name: "Panel", exact: true }).tap({ timeout: 10000 });
    console.log("after panel " + (await page.locator("#root").ariaSnapshot()).slice(0, 15000));
    const workshop = page.getByRole("button", { name: "Workshop", exact: true }).filter({ visible: true });
    await workshop.tap({ timeout: 10000 });
    console.log("after workshop " + (await page.locator("#root").ariaSnapshot()).slice(0, 15000));
  } finally { await browser.close(); }
} finally { await server.stop(true); }
