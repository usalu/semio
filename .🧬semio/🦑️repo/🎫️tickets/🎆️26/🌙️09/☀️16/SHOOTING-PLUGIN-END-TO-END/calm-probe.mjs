/** 🔬️ Serves the published bundle with logging spliced into the after-load calm poll, the typed-operation drain and the command turn, and prints their timeline. Usage (repo root): bun calm-probe.mjs <origin> [seconds] */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, seconds = "20"] = process.argv.slice(2);
const splice = [
  [/const (\w)=await (\w)\.poll\(\);/, (m, r, p) => `${m}console.log("PROBE poll "+JSON.stringify(${r}));`],
  [/(\w)\.set\((\w),(\w\w)\((\w\w)\.status\)\),(\w)\(\),(\w)\+=1,/, (m, P, L, ya, ne) => `console.log("PROBE drain "+${L}+" "+${ya}(${ne}.status)+" lane="+JSON.stringify(Z)+" ms="+Math.round(Q)+" patched="+q+" fx="+${ne}.effects.map(e=>e.tag+":"+(e.val?.target?.tag??e.val?.kind??"")).join(",")+" wake="+String(${ne}.nextWake&&JSON.stringify(${ne}.nextWake,(k,v)=>typeof v=="bigint"?String(v):v))),${m}`],
  [/(\w+)\.operation==="PollMediaExport"\)&&\((\w+)=\{operation:/, (m, te, q) => `${te}.operation==="PollMediaExport"),console.log("PROBE command "+${te}.operation+" "+${te}.actionId+" "+${te}.lane),(${te}.operation==="SubmitMediaExport"||${te}.operation==="PollMediaExport")&&(${q}={operation:`],
  [/function (\w+)\(t,e,n="Interactive",r\)\{return (\w+)\(/, (m, iu, DX) => `function ${iu}(t,e,n="Interactive",r){const id=(globalThis.__lane=(globalThis.__lane??0)+1),run=e;console.log("PROBE lane-queued "+id+" "+n+" "+new Error().stack.split("\\n").slice(2,4).map(s=>s.trim().replace(/\\(?https?:\\/\\/[^/]+\\/assets\\//,"")).join(" <- "));e=async()=>{console.log("PROBE lane-start "+id);try{return await run()}finally{console.log("PROBE lane-end "+id)}};return ${DX}(`],
  [/async function (\w+)\(t,e,n,r=!0\)\{const i=(\w+)\(t\),o=i\.open\(`\$\{t\}:\$\{e\}`,r\);/, m => `${m}console.log("PROBE call "+e);`],
  [/submitTurn:\((\w),(\w),(\w)\)=>\((\w)\.touch\(\1\),(\w+)\(([^()]*)\)\)/, (m, v, S, I, r, ppt, args) => `submitTurn:(${v},${S},${I})=>{${r}.touch(${v});const n=(globalThis.__turn=(globalThis.__turn??0)+1),at=performance.now();console.log("PROBE turn "+n+" events="+${S}.map(x=>x.kind).join(",")+" page="+!!${I}?.commandPage+" lane="+${I}?.lane);return ${ppt}(${args}).then(x=>{console.log("PROBE turned "+n+" ms="+Math.round(performance.now()-at)+" "+JSON.stringify(x.status,(k,v)=>typeof v=="bigint"?String(v):v)+" ingress="+x.commandIngress?.tag+" fx="+x.effects.map(e=>e.tag+":"+(e.val?.target?.tag??e.val?.kind??"")).join(",")+" ui="+x.uiPatches.length+" fuel="+x.fuelUsed);return x})}`],
  [/async function (\w+)\(t,e,n=(\w+)\)\{const r=await t\?\.calmAfterLoad/, (m) => m.replace("{const r=", `{console.log("PROBE calm-start "+e+" "+n+" "+new Error().stack.split("\\n").slice(2,5).map(s=>s.trim().replace(/https?:\\/\\/[^/]+\\/assets\\//,"")).join(" <- "));const r=`)],
];
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), ...process.env.SEMIO_PROBE_GPU ? { args: ["--use-angle=metal", "--ignore-gpu-blocklist"] } : {}, channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } })).newPage();
await page.route("**/assets/*.js", async route => {
  const response = await route.fetch();
  let body = await response.text();
  if (body.includes("load.not-calm")) for (const [pattern, by] of splice) { if (!pattern.test(body)) console.log("no splice", String(pattern).slice(0, 60)); body = body.replace(pattern, by); }
  await route.fulfill({ response, body });
});
let started = performance.now();
const said = message => console.log(((performance.now() - started) / 1000).toFixed(2), message);
await page.addInitScript(() => { let cover = false, drawing = false; new MutationObserver(() => { const now = !!document.querySelector("[data-semio-document-switch]"); if (now !== cover) { cover = now; console.log(now ? "PROBE cover up" : "PROBE cover down"); } if (!drawing && document.querySelector(".semio-icon-render-host img")) { drawing = true; console.log("PROBE drawing"); } }).observe(document, { subtree: true, childList: true }); });
await page.addInitScript(() => setInterval((() => { let last = performance.now(); return () => { const now = performance.now(); if (now - last > 300) console.log(`PROBE blocked ${Math.round(now - last)} ms`); last = now; }; })(), 50));
page.on("console", message => said(message.text().slice(0, 400)));
page.on("pageerror", error => said(`pageerror ${error.message}`));
await page.goto(origin, { waitUntil: "domcontentloaded" });
await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 120_000 }).then(() => said("drawing shown"));
await page.waitForTimeout(Number(seconds) * 1000);
await browser.close();
