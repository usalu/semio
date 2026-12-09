import { chromium, session } from "./journey-kit.ts";

/** 🔬️ Diagnostic driver: times each sub-step of a new-document session against PDF_PANE_URL. */
const t0 = Date.now();
const log = (message: string) => console.log(`${((Date.now() - t0) / 1000).toFixed(1)}s ${message}`);
const browser = await chromium.launch();
try {
  log("session start");
  const pane = await session(browser, "en-US", "diag");
  log("session ready");
  const title = pane.page.getByRole("textbox", { name: "Title", exact: true }).first();
  await title.waitFor({ state: "visible", timeout: 30_000 });
  log("title visible");
  await title.fill("Edited in English");
  await title.press("Enter");
  log("title filled");
  const result = await pane.insertText("Hello World");
  log(`insertText ${JSON.stringify(result)}`);
  const saved = await pane.save("diag.pdf");
  log(`saved ${saved.bytes.byteLength}`);
  await pane.context.close();
} finally {
  await browser.close();
}
