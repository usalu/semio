/** 🚀️ Cold and warm load of several deployments, in turn: a fresh profile's first visit, then a reload; time to the ready interface, the drawn plan and the drawn 3D window, and every console error or warning. usage: bun boot-1228.mjs <rounds> <url>... */
import { createRequire } from "node:module";
import { installProbe, messageBytes } from "../bim-editor-speed.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [rounds, ...urls] = process.argv.slice(2), seen = {};
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (let round = 0; round < Number(rounds); round += 1) for (const url of urls) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" }), page = await context.newPage(), lines = [];
  page.on("console", (line) => ["error", "warning"].includes(line.type()) && lines.push(`${line.type()} ${line.text().slice(0, 200)}`));
  page.on("pageerror", (error) => lines.push(`pageerror ${error.message.slice(0, 200)}`));
  await page.addInitScript(`(${installProbe})(${messageBytes}, false)`);
  for (const visit of ["cold", "warm"]) {
    const started = Date.now();
    try {
      await (visit === "cold" ? page.goto(url) : page.reload()); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 180000 });
      const ready = Date.now() - started, plan = Math.round(await page.evaluate(`__bimSpeed.firstComplete("bim-edit-plan", false, 180000)`) ?? -1), world = Math.round(await page.evaluate(`__bimSpeed.firstComplete("bim-edit-world", true, 180000)`) ?? -1);
      console.log(`${url} ${visit} ${round + 1}: ready ${ready} ms, plan ${plan} ms, 3D ${world} ms`);
      (seen[`${url} ${visit}`] ??= []).push([ready, plan, world]);
    } catch (error) { console.log(`${url} ${visit} ${round + 1}: stopped ${error.message.split("\n")[0]}`); }
    await page.waitForTimeout(6000);
  }
  console.log(`${url} console ${lines.length}: ${JSON.stringify([...new Set(lines)].slice(0, 6))}`);
  await context.close();
}
for (const [key, rows] of Object.entries(seen)) console.log(`median ${key}: ${[0, 1, 2].map((at) => rows.map((row) => row[at]).sort((a, b) => a - b)[rows.length >> 1]).join(" / ")} ms (ready / plan / 3D, n=${rows.length})`);
await browser.close();
