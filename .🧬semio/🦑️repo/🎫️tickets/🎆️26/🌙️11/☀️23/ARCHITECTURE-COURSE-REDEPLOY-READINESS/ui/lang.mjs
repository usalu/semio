/** 🌐️ Collects every visible text, label and title of each screen in German and English and reports raw keys and words of the other language. */
import { launch, open, VIEWPORTS, out } from "./lib.mjs";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
const screens = ",quizzes,energy,parametric,grasshopper,excel,bim,optimization,assignments,clips,board,badges,prefs,learner,physics,ventilation,heating,cooling,demand,parametric-design,grasshopper-data,excel-workbook,bim-concepts,optimization-decisions,parametrization,typology,highrise,heating-cooling,clip-physical-fundamentals,clip-excel-anatomy".split(",");
const EN = /\b(the|and|your|you|with|from|this|that|are|not|yet|please|open|close|back|next|start|submit|loading|error|failed|retry|sign|select)\b/i;
const DE = /\b(der|die|das|und|nicht|noch|bitte|dein|deine|mit|von|für|wird|werden|einen|eine|zurück|weiter|starten|laden|fehler|anmelden)\b/i;
const browser = await launch();
const res = {};
for (const loc of ["de", "en"]) {
  const { page, context } = await open(browser, VIEWPORTS.find(v => v[0] === "1280x800"), { locale: loc === "de" ? "de-DE" : "en-US" });
  await page.addInitScript(l => { window.localStorage?.setItem("semio.course.architecture.introduced", "true"); window.localStorage?.setItem("semio.course.architecture.preferences", JSON.stringify({ locale: l })); }, loc);
  await page.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded", timeout: 120000 });
  await page.waitForSelector("[data-course-grid]", { timeout: 60000 });
  page.on("crash", () => console.log("renderer crash", loc));
  for (const s of screens) {
    let texts;
    for (let attempt = 0; attempt < 3 && !texts; attempt++) try {
    await page.evaluate(h => { location.hash = h; }, s);
    await page.waitForTimeout(1200);
    texts = await page.evaluate(() => {
      const out = new Set();
      for (const e of document.querySelectorAll("body *")) {
        if (e.closest("[data-pet],svg,script,style,[inert]")) continue;
        for (const n of e.childNodes) if (n.nodeType === 3 && n.textContent.trim().length > 1) out.add(n.textContent.trim());
        for (const a of ["aria-label", "title", "placeholder", "alt"]) { const v = e.getAttribute(a); if (v && v.length > 1) out.add(v); }
      }
      return [...out];
    });
    } catch (e) { console.log("retry", s, String(e).split("\n")[0]); await page.waitForTimeout(4000); }
    for (const t of texts ?? []) {
      const isKey = /^[a-z]+(\.[a-zA-Z0-9-]+){1,}$/.test(t) && !/\.(pdf|json|png|ai)$/.test(t);
      const wrong = loc === "de" ? EN.test(t) && !DE.test(t) : DE.test(t) && !EN.test(t);
      if (isKey || wrong) (res[`${loc}:${t.slice(0, 120)}`] ??= []).push(s || "overview");
    }
  }
  await context.close();
}
await browser.close();
writeFileSync(join(out, "lang.json"), JSON.stringify(res, null, 1));
for (const [k, v] of Object.entries(res)) console.log(k, "|", [...new Set(v)].slice(0, 4).join(","));
