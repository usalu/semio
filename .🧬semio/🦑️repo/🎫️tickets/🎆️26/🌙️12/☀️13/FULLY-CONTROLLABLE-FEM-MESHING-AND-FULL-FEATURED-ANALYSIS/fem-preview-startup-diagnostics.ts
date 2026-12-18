import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const origins = process.argv.slice(2).map(origin => new URL(origin));
if (!origins.length || origins.some(origin => origin.hostname !== "127.0.0.1" || origin.protocol !== "http:")) throw Error("Pass loopback HTTP preview origins");

const browser = await chromium.launch();
try {
  for (const origin of origins) {
    const page = await browser.newPage();
    const errors: string[] = [];
    const failedRequests: Promise<void>[] = [];
    const runtime = await page.context().newCDPSession(page);
    await runtime.send("Runtime.enable");
    runtime.on("Runtime.exceptionThrown", ({ exceptionDetails }) => {
      errors.push(exceptionDetails.exception?.description ?? exceptionDetails.text);
    });
    page.on("pageerror", error => {
      if (error.stack || error.message) errors.push(error.stack || error.message);
    });
    page.on("console", message => {
      if (message.type() === "error" && message.text()) errors.push(message.text());
    });
    page.on("response", response => {
      if (response.status() < 400) return;
      const request = `${response.status()} ${decodeURI(response.url())}`;
      errors.push(request);
      if (response.status() !== 500) return;
      failedRequests.push(response.text().then(text => {
        const detail = /const error = \{"message":("(?:[^"\\]|\\.)*")/.exec(text);
        if (detail) errors.push(JSON.parse(detail[1]));
      }).catch(() => undefined));
    });
    const response = await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 15_000 });
    await page.locator("body").waitFor();
    await page.waitForFunction(() => document.body.innerText.trim().length > 0, undefined, { timeout: 3000 }).catch(() => undefined);
    await Promise.all(failedRequests);
    console.log(JSON.stringify({ origin: origin.href, status: response?.status(), errors: [...new Set(errors)].slice(0, 20), text: (await page.locator("body").innerText()).slice(0, 600) }));
    await page.close();
  }
} finally {
  await browser.close();
}
