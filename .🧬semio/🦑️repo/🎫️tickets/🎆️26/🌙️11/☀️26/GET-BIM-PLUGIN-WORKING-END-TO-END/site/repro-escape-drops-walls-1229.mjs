/** 🔬️ Five walls clicked in a chain 150 ms apart, then the tool left with Escape at once (or after 30 s): how many are in the model a minute later? Family House x3 at 20 m, or the Demo House.
 * usage: BASE=url bun repro-escape-drops-walls-1229.mjs [x3|demo] [at-once,waited]  (writes acc1229/escape/<port>-<model>/log.json) */
import { launch, visit, out, save, copiesFile, TAG } from "./lib-1229.mjs";
const [which = "x3", modes = "waited,at-once"] = process.argv.slice(2), folder = out("escape", `${TAG}-${which}`), browser = await launch(), log = [];
const say = (text) => { log.push(text); console.log(text); save(folder, "log.json", log); };
const made = which === "x3" ? await copiesFile(browser, folder, 3, 20) : null;
for (const mode of modes.split(",")) {
  const run = await visit(browser, folder), { page, driver } = run;
  try {
    if (made) { await run.importFile(made.file); await run.untilWalls(made.walls); await page.waitForTimeout(25000); }
    const before = (await driver.counts()).wall;
    await driver.focus("plan"); await driver.arm("w"); await page.waitForTimeout(3000);
    const area = await driver.surface("plan").boundingBox();
    for (const [i, fx] of [0.1, 0.25, 0.4, 0.55, 0.7, 0.85].entries()) { await page.mouse.click(area.x + area.width * fx, area.y + area.height * (i % 2 ? 0.14 : 0.07)); await page.waitForTimeout(150); }
    if (mode === "waited") await page.waitForTimeout(30000);
    await page.keyboard.press("Escape"); await page.keyboard.press("Escape");
    await page.waitForTimeout(1500); await run.shot(`${mode}-escaped`);
    const said = (await page.locator('[role="alert"]').allInnerTexts()).filter((t) => t && t !== "No problems");
    await page.waitForTimeout(60000); await run.shot(`${mode}-60s`);
    say(`${TAG} ${which} Escape ${mode}: walls ${before} -> ${(await driver.counts()).wall} (6 points, 5 walls); said ${JSON.stringify(said)}; console ${JSON.stringify([...new Set(run.console.filter((l) => !/memory/.test(l)))].slice(0, 6))}`);
  } catch (error) { say(`${mode} stopped ${error.message.split("\n")[0]}`); await run.shot(`${mode}-stopped`); }
  await run.close();
}
await browser.close();
