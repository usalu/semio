/** 🖼️ Walks every hash screen of the dev page on the given viewports and modes; writes screenshots and a JSON of audit issues. Usage: node screens.mjs <viewport,viewport|all> [mode] — env LOCALE SCHEME MOTION FORCED ZOOM SCREENS=a,b */
import { launch, open, VIEWPORTS, audit, out } from "./lib.mjs";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
const [vpArg = "all", mode = "base"] = process.argv.slice(2);
const list = vpArg === "all" ? VIEWPORTS : VIEWPORTS.filter(v => vpArg.split(",").includes(v[0]));
const screens = (process.env.SCREENS ?? ",quizzes,energy,parametric,assignments,clips,board,badges,prefs,learner,physics,parametric-design,grasshopper-data,excel-workbook,bim-concepts,optimization-decisions,parametrization,clip-physical-fundamentals").split(",");
const locale = process.env.LOCALE ?? "de-DE", scheme = process.env.SCHEME ?? "light";
const result = {};
for (const vp of list) {
  const browser = await launch();
  try {
  const zoom = process.env.ZOOM === "2";
  const v = zoom ? [vp[0], Math.round(vp[1] / 2), Math.round(vp[2] / 2), vp[3]] : vp;
  const { page, logs, context } = await open(browser, v, { locale, scheme, reducedMotion: process.env.MOTION, forcedColors: process.env.FORCED, dpr: zoom ? 2 : 1 });
  await page.addInitScript(l => { window.localStorage?.setItem("semio.course.architecture.introduced", "true"); if (l) window.localStorage?.setItem("semio.course.architecture.preferences", JSON.stringify({ locale: l })); }, locale.startsWith("en") ? "en" : undefined);
  await page.goto("http://127.0.0.1:6061/?preview=1", { waitUntil: "domcontentloaded", timeout: 120000 });
  await page.waitForSelector("[data-course-grid]", { timeout: 60000 });
  await page.waitForTimeout(2000);
  for (const s of screens) {
    await page.evaluate(h => { location.hash = h; }, s);
    await page.waitForTimeout(1800);
    const tag = `${vp[0]}-${mode}-${s || "overview"}`;
    await page.screenshot({ path: join(out, `${tag}.png`), timeout: 60000 }).catch(() => {});
    const r = await page.evaluate(audit);
    result[tag] = r.issues;
  }
  result[`${vp[0]}-${mode}-console`] = [...new Set(logs)];
  await context.close();
  } catch (e) { result[`${vp[0]}-${mode}-crash`] = [String(e).slice(0, 200)]; }
  await browser.close().catch(() => {});
  writeFileSync(join(out, `screens-${mode}.json`), JSON.stringify(result, null, 1));
}
for (const [k, v] of Object.entries(result)) if (v.length) console.log(k, v.length, "\n  " + v.slice(0, Number(process.env.TOP ?? 6)).join("\n  "));
