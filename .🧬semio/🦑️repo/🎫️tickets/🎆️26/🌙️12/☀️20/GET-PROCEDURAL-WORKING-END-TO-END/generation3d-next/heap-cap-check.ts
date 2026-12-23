/** 🧠️ Reads the script heap limit of a browser launched the way the journeys launch it: `bun <this file> [origin]`; exits 1 above 1.5 GiB. */
import { launchBrowserV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const browser = await launchBrowserV1();
try {
  const page = await browser.newPage();
  await page.goto(process.argv[2] ?? "about:blank");
  const limit = await page.evaluate(() => (performance as unknown as { memory: { jsHeapSizeLimit: number } }).memory.jsHeapSizeLimit);
  console.log(`jsHeapSizeLimit ${limit} bytes (${(limit / 2 ** 20).toFixed(0)} MiB)`);
  process.exitCode = limit <= 1.5 * 2 ** 30 ? 0 : 1;
} finally {
  await browser.close();
}
