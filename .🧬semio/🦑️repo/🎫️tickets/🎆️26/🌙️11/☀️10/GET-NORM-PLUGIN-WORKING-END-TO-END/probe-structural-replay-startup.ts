#!/usr/bin/env repo
import { normRouteChromiumV1 } from "../../../../../../../✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🏃️driver/🟦️.ts";

const origin = process.env.PLAYWRIGHT_BASE_URL;
if (!origin) throw Error("The verified Play replay origin is required");
const route = process.argv[2] ?? "en1992";
if (!/^[a-z][a-z0-9]+$/u.test(route)) throw Error("A Standards route identifier is required");
const browser = await normRouteChromiumV1().launch({ args: ["--in-process-gpu", "--enable-unsafe-swiftshader"] });
try {
  const page = await browser.newPage({ locale: "en" });
  const messages = new Set<string>();
  const report = (message: string) => {
    if (!messages.has(message) && messages.size < 60) console.log(message);
    messages.add(message);
  };
  const startupError = Promise.withResolvers<void>();
  page.on("pageerror", error => { report(String(error)); startupError.resolve(); });
  page.on("console", message => { if (message.type() === "error") report(message.text()); });
  page.on("requestfailed", request => report(`${request.failure()?.errorText} ${request.url()}`));
  page.on("response", response => { if (response.status() >= 400) report(`${response.status()} ${response.url()}`); });
  await page.goto(new URL(`#${route}`, origin).href, { waitUntil: "commit", timeout: 20_000 });
  const shell = page.locator(`[data-shell-id="${route}"]:is([data-shell-ready], [data-shell-error])`);
  await Promise.race([shell.waitFor({ timeout: 30_000 }).catch(() => undefined), startupError.promise]);
  console.log(await page.evaluate(() => ({
    title: document.title,
    shells: [...document.querySelectorAll<HTMLElement>("[data-shell-id]")].map(node => ({
      id: node.dataset.shellId, ready: node.dataset.shellReady, error: node.getAttribute("data-shell-error")
    })),
    text: document.body.innerText.slice(0, 1000),
  })));
} finally { await browser.close(); }
