import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";
import vectors from "./pages-entry-vectors.json" with { type: "json" };

const [url] = process.argv.slice(2);
assert(url, "Expected the local Pages URL");
const origin = new URL(url).origin;
for (const row of vectors) {
  const browser = await launchBrowserV1({
    executablePath: process.env.CHROME_PATH, headless: true, args: ["--enable-unsafe-swiftshader"],
  });
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US" });
    const target = new URL(row.route, origin);
    const external = new Set<string>();
    const exceptions: string[] = [];
    const diagnostics: string[] = [];
    const record = (value: string) => { if (diagnostics.length < 20) diagnostics.push(value.slice(0, 320)); };
    page.on("requestfailed", request => record(`${new URL(request.url()).pathname}: ${request.failure()?.errorText}`));
    page.on("console", message => { if (message.type() === "error") record(message.text()); });
    page.on("request", request => {
      const address = new URL(request.url());
      if (["https:", "http:"].includes(address.protocol) && address.origin !== origin) external.add(address.origin);
    });
    page.on("pageerror", error => exceptions.push(error.message));
    try {
      if (row.fallback && process.env.SEMIO_PAGES_NATIVE_FALLBACK !== "1") {
        const fallback = new URL(row.fallback, origin).href;
        await page.route(address => address.href === target.href, async route => {
          const response = await route.fetch({ url: fallback });
          assert(response.ok(), "Pages fallback bytes are missing");
          await route.fulfill({ response, status: row.status });
        });
      }
      const reply = await page.goto(target.href, { waitUntil: "domcontentloaded", timeout: 120000 });
      assert.equal(reply?.status(), row.status, row.name);
      await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ state: "visible", timeout: 120000 });
      const image = page.locator(".semio-icon-render-host img").first();
      await image.waitFor({ state: "visible", timeout: 120000 });
      const drawing = await image.evaluate(async (element: HTMLImageElement) => {
        await element.decode();
        return { width: element.naturalWidth, height: element.naturalHeight };
      });
      assert(drawing.width > 0 && drawing.height > 0, `Empty drawing from ${row.name}`);
      assert.equal(page.url(), target.href, `Unexpected redirect from ${row.name}`);
      assert.deepEqual([...external], [], `Off-origin requests from ${row.name}`);
      assert.deepEqual(exceptions, [], `Browser exceptions from ${row.name}`);
      console.log(JSON.stringify({ entry: row.name, status: reply!.status(), route: target.pathname, drawing }));
    } catch (error) {
      const body = await page.locator("body").innerText({ timeout: 1000 }).catch(() => "");
      console.error(JSON.stringify({ entry: row.name, diagnostics, exceptions, body: body.slice(0, 1000) }));
      throw error;
    }
  } finally {
    await browser.close();
  }
}
