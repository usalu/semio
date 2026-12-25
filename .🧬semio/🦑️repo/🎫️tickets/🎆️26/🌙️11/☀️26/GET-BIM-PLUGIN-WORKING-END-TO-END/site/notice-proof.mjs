/** 🧾️ The two fixes of the false "document changed" notice, substituted into the served script (nothing on disk changes), each alone and together: six walls typed with no gap between the keys, each followed by one
 * undo and one redo, the walls counted in an IFC4 export. `served` changes nothing, `adoption` remembers started operations so a later command cannot adopt their pages, `turns` makes line actions wait for one another.
 * usage from the repository root: bun notice-proof.mjs <url> <folder> <language:mode>... ; exit 1 when a mode with a fix shows a notice or a wrong count. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
import { readHouse } from "./ifc-walls.mjs";

const [url, out, ...runs] = process.argv.slice(2), folder = resolve(out); mkdirSync(folder, { recursive: true });
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const NOTICE = /changed while|Dokument hat sich/u;
const ADOPTION = [
  [/(\w+)\.sequence!==0\|\|!(\w+)\.adopts\|\|!this\.live\.has\(\2\)\?!1:/gu, (_, token, call) => `${token}.sequence!==0||!${call}.adopts||!this.live.has(${call})||globalThis.semioStarted?.has(\`\${${token}.receiver}/\${${token}.operation}\`)&&++globalThis.semioRefused?!1:`],
  [/(const (\w+)=await T2e\(j,he,me,re=>h\(O,re\),L,oe\);)/gu, (_, line, settled) => `${line}try{for(const e of ${settled}.effects){const b=D0(e,O);if(!b)continue;const f=sv(b);if(f.Invocation&&f.Invocation.in_reply_to===H.seq&&f.Invocation.output.length){const v=dr(new Uint8Array(f.Invocation.output));if(v&&typeof v.operationId==="string")(globalThis.semioStarted??=new Set).add(O+"/"+v.operationId),globalThis.semioNoted++}}}catch(e){globalThis.semioFailed=String(e)}`],
];
const TURNS = [[/=([\w$]+)===0\?void 0:await ([\w$]+)\(([\w$]+)\);(let [\w$]+,[\w$]+=!1;try\{[\w$]+=[\w$]+\?\.taskTitle===void 0\?void 0:[\w$]+\(\{title:[\w$]+\.taskTitle,actionId:([\w$]+)\.commandAddress)/gu, (_, attempt, enter, session, rest, action) => `=${attempt}===0&&!/^engagement(Input|Submit|PossibleSelect)$/.test(${action}.action)?void 0:await ${enter}(${session});${rest}`]];
const PATCHES = { served: [], adoption: ADOPTION, turns: TURNS, both: [...ADOPTION, ...TURNS] };
let bad = false;

for (const run of runs) {
  const [language, mode] = run.split(":"), applied = new Map();
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB", acceptDownloads: true });
  await context.addInitScript(() => { window.semioNoted = 0; window.semioRefused = 0; window.noticed = 0; new MutationObserver((records) => { for (const record of records) for (const node of record.addedNodes) if (/changed while|Dokument hat sich/u.test(node.textContent ?? "")) window.noticed += 1; }).observe(document, { subtree: true, childList: true }); });
  if (PATCHES[mode].length) await context.route(/\.js(\?|$)/u, async (route) => {
    const reply = await route.fetch(); let body = await reply.text();
    PATCHES[mode].forEach(([pattern, replacement], index) => { body = body.replace(pattern, (...found) => { applied.set(index, (applied.get(index) ?? 0) + 1); return replacement(...found); }); });
    await route.fulfill({ response: reply, body });
  });
  const page = await context.newPage(), driver = createDriver(page, url, folder, language), rows = []; page.setDefaultTimeout(10000);
  const walls = async () => Object.keys(readHouse((await driver.download(`${language}-${mode}.ifc`, () => driver.action("plan", "exportModel", { format: "ifc4" }))).toString("utf8")).walls).length;
  const noticed = async () => (await page.evaluate(() => window.noticed)) > 0 || (await page.getByText(NOTICE).count()) > 0;
  const clear = () => page.evaluate(() => { window.noticed = 0; });
  try {
    await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
    for (let index = 0; index < 6; index += 1) {
      const before = index ? rows.at(-1).redone : 4;
      await driver.focus("plan"); await driver.arm("w"); await page.waitForTimeout(600); await clear();
      for (const point of [`${-4 - index},-3`, `${-4 - index},-1`]) await driver.enter(point);
      await page.waitForTimeout(1500);
      const row = { typedNotice: await noticed(), before }; rows.push(row);
      await driver.idle(); row.typed = await walls();
      await driver.focus("plan"); await clear(); await driver.undo(1); await page.waitForTimeout(1500); row.undone = await walls();
      await driver.focus("plan"); await driver.press("ControlOrMeta+Shift+z"); await page.waitForTimeout(2500); row.redone = await walls();
      row.historyNotice = await noticed();
    }
  } catch (error) { console.log(`${run} stopped after ${rows.length}: ${String(error.message).split("\n")[0]}`); await page.screenshot({ path: resolve(folder, `${language}-${mode}-stopped.png`) }).catch(() => {}); }
  const done = rows.filter((row) => row.redone !== undefined), count = (holds) => done.filter(holds).length;
  const inPage = await page.evaluate(() => ({ noted: window.semioNoted, refused: window.semioRefused, failed: window.semioFailed })).catch(() => ({}));
  const summary = { runs: done.length, typedNotices: rows.filter((row) => row.typedNotice).length, oneWallEach: count((row) => row.typed === row.before + 1), undoOk: count((row) => row.undone === row.typed - 1), redoOk: count((row) => row.redone === row.typed), historyNotices: count((row) => row.historyNotice), substituted: [...applied.values()], ...inPage };
  console.log(`${run} ${JSON.stringify(summary)}`);
  if (mode !== "served" && !(done.length === 6 && !summary.typedNotices && !summary.historyNotices && summary.oneWallEach === 6 && summary.undoOk === 6 && summary.redoOk === 6)) bad = true;
  await context.close();
}
await browser.close();
process.exit(bad ? 1 : 0);
