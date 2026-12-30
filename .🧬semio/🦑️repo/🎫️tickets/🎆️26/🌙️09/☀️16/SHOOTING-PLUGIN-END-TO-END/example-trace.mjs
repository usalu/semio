/** 🧶️ Runs the returning-visit example switch on a bundle with logging spliced into the document-opening state and the document open path. Usage: bun example-trace.mjs <origin> */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, visits = "2", picks = "1"] = process.argv.slice(2);
const at = "new Error().stack.split(\"\\n\").slice(2,30).map(s=>s.trim().replace(/https?:\\/\\/[^/]+\\/assets\\//,\"\")).join(\" <- \")";
const splice = [
  [/(\w+)\.some\((\w+)=>\2\.kind==="folder"\|\|\2\.kind==="browser"&&\2\.epoch!==void 0\);(?=\1\.some\(\w+=>\w+\.kind==="folder"&&\w+\(\w+\.path\)\)&&\w+\.loading\((\w+)\.documentId)/, (m, b, x, ref) => `console.log("PROBE open "+${ref}.documentId+" "+JSON.stringify(${b}));${m}`],
  [/if\((\w+)\.length===0\)\{const (\w+)=await (\w+)\.handle\.readAppDocumentIdentity\(\3\.session\.instanceId\);/, (m, list, id, owner) => `console.log("PROBE retire instance="+${owner}.session.instanceId+" sessions="+${list}.length+" initialized="+${owner}.session.documentInitialized);${m}${"console.log('PROBE retired-identity '+"}${id}.parent_document_id);`],
  [/(if\(!(\w+)\)return null;let (\w+)=\2\.session;)/, (m, all, j, q) => `${m}console.log("PROBE target inst="+${q}.instanceId+" "+${q}.app.id+" "+${at});`],
  [/const (\w+)=async\(\)=>\{(\w+)\.receipt=await (\w+)\((\w+),(\w+),(\w+),(\w+),(\w+),(\w+),"editor",(\w+)\)\?\?void 0,/, m => m.replace("async()=>{", "async()=>{console.log('PROBE rebind');")],
  [/const (\w+)=await (\w+)\(\);if\(!(\w+)\(\1\)\)return await (\w+)\(\),\1;/, (m, o) => `console.log("PROBE load-begin");const ${o}=await ${m.slice(m.indexOf("await ") + 6, m.indexOf(";"))};console.log("PROBE load-end "+JSON.stringify(${o},(k,v)=>typeof v=="bigint"?String(v):v));${m.slice(m.indexOf(";") + 1)}`],
  [/\}catch\((\w+)\)\{throw (\w+)\?(\w+)\((\w+),"editor"\):await (\w+)\(\),\1\}/, (m, e) => m.replace(`catch(${e}){`, `catch(${e}){console.log("PROBE replace-failed "+String(${e}&&${e}.stack||${e})+" "+(${e}&&${e}.errors?${e}.errors.map(x=>String(x&&x.stack||x)).join(" | "):""));`)],
];
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), args: ["--use-angle=metal", "--ignore-gpu-blocklist"], channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } })).newPage();
await page.route("**/assets/*.js", async route => {
  const response = await route.fetch();
  let body = await response.text();
  if (body.includes("natural-file.") || body.includes("Reading your document")) for (const [pattern, by] of splice) { if (pattern.test(body)) console.error("spliced"); body = body.replace(pattern, by); }
  await route.fulfill({ response, body });
});
page.on("console", message => { const text = message.text(); if (!text.startsWith("[TRACE]")) console.log(text.slice(0, 900)); });
await page.addInitScript(() => { Error.stackTraceLimit = 60; });
await page.goto(origin, { waitUntil: "domcontentloaded" });
await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 60_000 });
await page.waitForTimeout(4000);
for (let visit = 1; visit < Number(visits); visit++) {
  await page.reload({ waitUntil: "domcontentloaded" });
  await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 60_000 });
  await page.waitForTimeout(4000);
}
for (const pick of picks.split(",")) {
  console.log("PROBE switch " + pick);
  await page.getByRole("combobox", { name: "Example", exact: true }).click();
  await page.getByRole("option").nth(Number(pick)).click();
  await page.waitForTimeout(8_000);
  console.log("PROBE status " + await page.getByText(/Saving…|Saved in this browser/).first().innerText().catch(() => "?"), "cover " + await page.locator("[data-semio-document-opening]").count());
}
await browser.close();
