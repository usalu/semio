/** ⏱️ Opens each given PDF in a fresh page and reports the time to its opened notice and every stall line. */
import { BROWSER_ARGS, session, chromium } from "./journey-kit.ts";
const browser = await chromium.launch({ args: BROWSER_ARGS });
for (const path of process.argv.slice(2)) {
  const pane = await session(browser, "en-US", `scale-${path.split("/").at(-1)}`), lines: string[] = [], started = Date.now();
  pane.page.on("console", message => { if (/stalled|continuation|TRACE/u.test(message.text())) lines.push(`${Date.now() - started} ${message.text().slice(0, 260)}`); });
  const result = await pane.open(path, 240_000).catch(error => String(error).slice(0, 300));
  console.log(path.split("/").at(-1), Date.now() - started, JSON.stringify(result)?.slice(0, 300), "\n  " + lines.slice(-6).join("\n  "));
  await pane.close();
}
await browser.close();
