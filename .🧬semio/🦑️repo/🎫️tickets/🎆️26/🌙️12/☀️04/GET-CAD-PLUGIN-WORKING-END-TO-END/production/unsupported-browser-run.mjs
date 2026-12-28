/** 🛂 Verifies the localized packed startup state when the browser lacks JSPI. */
import assert from "node:assert/strict";
import { close, session, shape } from "./checks-lib.mjs";

const [url] = process.argv.slice(2);
assert.ok(url, "Pass the private packed site URL");
const cases = [
  ["en-US", /This browser cannot run/i],
  ["de-DE", /Browser kann/i],
];
const browsers = ["Chrome", "Edge", "Firefox", "Safari"];

try {
  for (const [locale, heading] of cases) {
    const { context, page, close: closeContext } = await session(url);
    try {
      const coreRequests = [];
      const pageErrors = [];
      page.on("request", request => {
        const path = new URL(request.url()).pathname;
        if (/\.wasm(?:[./]|$)/u.test(path) || path.includes("/semio-parts/")) coreRequests.push(request.url());
      });
      page.on("pageerror", error => pageErrors.push(error.message));
      await context.addInitScript(language => {
        Object.defineProperty(navigator, "language", { value: language });
        Object.defineProperty(navigator, "languages", { value: [language] });
        for (const name of ["Suspending", "promising"]) {
          Object.defineProperty(WebAssembly, name, { value: undefined });
        }
      }, locale);
      await page.goto(url, { waitUntil: "load" });
      const alert = page.getByRole("alert").filter({ hasText: "JSPI" });
      await alert.waitFor({ timeout: 10000 });
      const message = (await alert.innerText()).trim();
      assert.match(message, heading);
      for (const browser of browsers) assert.ok(message.includes(browser), `Missing ${browser} compatibility guidance`);
      assert.equal(await page.locator(shape).count(), 0, "Incompatible startup mounted a drawing");
      assert.deepEqual(coreRequests, [], "Incompatible startup requested the CAD Wasm core");
      assert.deepEqual(pageErrors, [], "Incompatible startup threw a browser exception");
      console.log(locale, message);
    } finally {
      await closeContext();
    }
  }
} finally {
  await close();
}
