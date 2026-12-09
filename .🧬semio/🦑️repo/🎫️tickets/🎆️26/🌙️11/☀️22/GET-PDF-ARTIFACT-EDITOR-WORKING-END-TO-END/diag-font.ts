import { chromium } from "./journey-kit.ts";

/** 🔬️ Diagnostic driver: does the headless shell block on system-font lookups (CoreText) for a family list or emoji text? */
const browser = await chromium.launch();
const quick = <T>(promise: Promise<T>) => Promise.race([promise, Bun.sleep(8000).then(() => "TIMEOUT")]);
for (const [name, html] of Object.entries({
  plain: "<p>hello</p>",
  system: `<p style="font-family:system-ui,-apple-system">hello</p>`,
  emoji: `<p>⌘️⌥️E 🧬 ✏️</p>`,
  mono: `<p style="font-family:ui-monospace,SFMono-Regular,Menlo,monospace">hello</p>`,
})) {
  const page = await browser.newPage();
  await page.setContent(html);
  console.log(name, await quick(page.evaluate(() => document.body.getBoundingClientRect().height)));
  await page.close();
}
await browser.close();
process.exit(0);
