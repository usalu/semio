/** 🏛️ Verifies the real held-capture Architect proof in an isolated browser. */
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium, type Page } from "playwright";

const target = process.argv[2];
assert.ok(target, "Pass a loopback proof URL or a staged Pages directory.");
const input = target.startsWith("http://") ? new URL(target) : undefined;
if (input) assert.ok(input.hostname === "127.0.0.1" &&
  input.pathname === "/" && !input.hash && !input.search && !input.username && !input.password);
const staged = input ? undefined : await (async () => {
  const { serveStaticSite } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
  return serveStaticSite(target);
})();
const origin = input ?? new URL(staged!.origin);
const viewport = { width: 1440, height: 900 };
const windowFor = (page: Page, id: string) => page.locator(`[data-surface-window-kind-id="architect-${id}"]`);
const closeStage = () => {
  staged?.server.closeAllConnections();
  staged?.server.close();
};
const browser = await chromium.launch({
  channel: existsSync(chromium.executablePath()) ? undefined : "chrome",
}).catch(error => { closeStage(); throw error; });
async function probe(locale: string, run: (page: Page) => Promise<void>) {
  const page = await browser.newPage({ locale, viewport });
  page.setDefaultTimeout(15_000);
  const fatal = Promise.withResolvers<never>();
  page.on("pageerror", error => fatal.reject(error));
  page.on("console", event => {
    const message = event.text();
    if (/plugin\.guest-panic|ordered-map root must be explicitly retired|actor architect#\d+ disposed/i.test(message))
      fatal.reject(new Error(message.slice(0, 1000)));
  });
  const test = async () => {
    await page.goto(new URL("/?example=demo", origin).href);
    await windowFor(page, "register").getByRole("button", { name: "Reception", exact: true }).waitFor();
    await run(page);
  };
  try { await Promise.race([test(), fatal.promise]); }
  finally { await page.context().close(); }
}
try {
  await probe("en-GB", async page => {
    const adjacency = windowFor(page, "adjacency");
    await adjacency.getByText("Reception ↔ Waiting [Required]", { exact: true }).click();
    await page.getByText("Catalogue", { exact: true }).click();
    await page.getByText("stakeholder", { exact: true }).click();
    await windowFor(page, "register").getByText(/stakeholder/i).first().waitFor();
    await page.getByText("Generate summary report", { exact: true }).click();
    await windowFor(page, "report").getByRole("treeitem", { name: "Overview", exact: true }).waitFor();
    await windowFor(page, "register").getByText("Add a block from the palette.", { exact: true }).waitFor({ state: "hidden" });
  });
  console.log("Catalogue register and report actions updated their target windows from another window.");
  for (const [locale, rename, menu] of [["en-GB", "Rename", "Catalogue"], ["de-CH", "Umbenennen", "Katalog"]]) {
    const started = performance.now();
    await probe(locale, async page => {
      await page.getByText(menu, { exact: true }).waitFor();
      const register = windowFor(page, "register");
      await register.getByRole("button", { name: "Reception", exact: true }).press("F2");
      const field = register.getByRole("textbox", { name: `${rename}: Reception`, exact: true });
      await field.fill("Arrival Desk");
      await field.press("Enter");
      const edited = register.getByRole("button", { name: "Arrival Desk", exact: true });
      await edited.waitFor();
      const graph = windowFor(page, "graph").getByText(/^Arrival Desk,/);
      const pair = windowFor(page, "adjacency").getByText(/^Arrival Desk ↔ Waiting /).first();
      await graph.first().waitFor();
      await pair.waitFor();
      const saved = page.locator('[data-semio-browser-documents="saved"]');
      await saved.waitFor({ state: "attached" });
      await page.goto(origin.href);
      await saved.waitFor({ state: "attached" });
      await edited.waitFor();
      await graph.first().waitFor();
      await pair.waitFor();
    });
    console.log(`${locale} edit, graph and reload passed in ${Math.round(performance.now() - started)} ms.`);
  }
} finally {
  try { await browser.close(); } finally { closeStage(); }
}
