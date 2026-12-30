/** 🔬️ Family House x3 imported, then walls clicked in the empty top of the plan: one with the tool armed and time to settle, then five in a row; a picture and the count after each step, every warning with its time.
 * usage: BASE=url bun probe-wall-after-import-1229.mjs [seconds to wait after the walls are on screen] */
import { launch, visit, out, save, copiesFile, TAG } from "./lib-1229.mjs";
const settle = Number(process.argv[2] ?? 30), folder = out("probe-wall", `${TAG}-${settle}`), browser = await launch(), log = [], zero = Date.now();
const say = (text) => { log.push(`${((Date.now() - zero) / 1000).toFixed(1)} ${text}`); console.log(log.at(-1)); save(folder, "log.json", log); };
const made = await copiesFile(browser, folder, 3, 20);
const run = await visit(browser, folder), { page, driver } = run;
page.on("console", (line) => ["error", "warning"].includes(line.type()) && !/CLIPDIAG/.test(line.text()) && say(`console ${line.text().slice(0, 250)}`));
try {
  await run.importFile(made.file); say("import asked");
  say(`walls on screen after ${await run.untilWalls(made.walls)} s`); await page.waitForTimeout(settle * 1000);
  const count = async () => (await driver.counts()).wall;
  await driver.focus("plan"); await run.shot("1-focused");
  await driver.arm("w"); await page.waitForTimeout(3000); await run.shot("2-armed"); say("armed");
  const area = await driver.surface("plan").boundingBox(), at = (fx, fy) => [area.x + area.width * fx, area.y + area.height * fy];
  say("click first wall"); await page.mouse.click(...at(0.15, 0.1)); await page.waitForTimeout(1000); await page.mouse.click(...at(0.8, 0.1)); await run.shot("3-clicked");
  await page.waitForTimeout(10000); await run.shot("4-after-10s");
  await page.keyboard.press("Escape"); await page.keyboard.press("Escape");
  say(`one wall: ${await count()} of ${made.walls + 1}`); await run.shot("5-counted");
  await driver.arm("w"); await page.waitForTimeout(2000);
  say("five in a row");
  for (const [i, fx] of [0.1, 0.25, 0.4, 0.55, 0.7, 0.85].entries()) { await page.mouse.click(...at(fx, i % 2 ? 0.22 : 0.18)); await page.waitForTimeout(150); }
  await run.shot("6-five-clicked"); await page.waitForTimeout(3000); await run.shot("7-five-3s");
  await page.waitForTimeout(20000); await page.keyboard.press("Escape"); await page.keyboard.press("Escape"); await run.shot("8-five-23s");
  say(`six walls: ${await count()} of ${made.walls + 6}`);
  const model = await run.model(); say(`exported walls ${Object.keys(model.walls).length}`);
} catch (error) { say(`stopped ${error.message.split("\n")[0]}`); await run.shot("stopped"); }
await browser.close();
