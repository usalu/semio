/** 🌿️ Export Model as gbXML and energy on the Demo House: what happens after Execute? usage: BASE=url bun probe-gbxml-1229.mjs */
import { launch, visit, out, TAG } from "./lib-1229.mjs";
const folder = out("gbxml", TAG), browser = await launch(), run = await visit(browser, folder), { page, driver } = run;
const lines = []; page.on("console", (l) => !/CLIPDIAG/.test(l.text()) && lines.push(`${l.type()} ${l.text().slice(0, 300)}`));
for (const format of ["gbxml", "energy"]) {
  const got = []; const on = (d) => got.push(d.suggestedFilename()); page.on("download", on); lines.length = 0;
  await driver.action("plan", "exportModel", { format });
  for (const t of [2, 8, 20]) { await page.waitForTimeout(t * 1000); await run.shot(`${format}-${t}`); }
  const text = (await page.evaluate(() => document.body.innerText)).split("\n").filter((l) => /gbxml|energy|export|fail|could not|zone|room|cannot/i.test(l));
  console.log(format, "downloads", got, "screen", JSON.stringify(text.slice(0, 12)), "console", JSON.stringify(lines.filter((l) => /error|warn|fault|export/i.test(l)).slice(0, 8)));
  page.off("download", on); await page.keyboard.press("Escape"); await page.reload(); await run.ready();
}
await browser.close();
