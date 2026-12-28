import assert from "node:assert/strict";
import { chromium } from "playwright";

const origin = process.argv[2];
const readback = process.argv.includes("--readback");
const libraryOnly = process.argv.includes("--library-only");
const liveProgram = process.argv.includes("--live-program");
assert(origin);
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
try {
  const context = await browser.newContext({ locale: "en", serviceWorkers: "block" });
  const page = await context.newPage();
  page.on("console", message => {
    if (message.text().includes("[archive-trace]") || message.type() === "error") console.log(message.text());
  });
  await page.route("**/assets/chunk-DP6JzImh.js", async route => {
    const response = await route.fetch();
    let body = await response.text();
    const insert = (anchor, statement) => {
      assert(body.includes(anchor), anchor);
      body = body.replace(anchor, statement);
    };
    insert("qe=Fe?.receipt;if(ve===null", 'qe=Fe?.receipt;console.info("[archive-trace] replace",JSON.stringify({host:ve!==null,key:Ve,active:Fe?.instanceId,role:Fe?.role,receipt:qe?.runtimeKey,app:Xe?.id,primary:ve?.instance?.()}));if(ve===null');
    insert("ve.close(qe),Fe.receipt=void 0;try", 'console.info("[archive-trace] close",qe.runtimeKey,qe.clientInstanceId,ke),ve.close(qe),Fe.receipt=void 0;try');
    insert("const Ge=await Re();if(!De(Ge))", 'const Ge=await Re();console.info("[archive-trace] settled",Ge.kind,await Je());if(!De(Ge))');
    insert("async function Ne(ge){", 'async function Ne(ge){console.info("[archive-trace] keep",ge.name);');
    insert("try{Xe();const Qe=await ge.archive();Xe();const qe=await xe", 'try{console.info("[archive-trace] key",ve);Xe();const Qe=await ge.archive();console.info("[archive-trace] archive",Qe.length);Xe();const qe=await xe');
    insert("if(!je.ok)throw new Error(`browser-document.not-stored:", 'console.info("[archive-trace] write",je.ok);if(!je.ok)throw new Error(`browser-document.not-stored:');
    insert("return Xe(),ee.keep(Pe,ve),Ve}catch(Qe){const qe=[];", 'return Xe(),ee.keep(Pe,ve),Ve}catch(Qe){console.info("[archive-trace] keep failed",String(Qe));const qe=[];');
    insert('console.error("[os-shell] the document did not open', 'console.info("[archive-trace] merge refused",u.documentId,u.clientInstanceId);console.error("[os-shell] the document did not open');
    insert("if(Ve=await S.open(ve,", 'globalThis.__drawStoredDemoArchive=Qe;console.info("[archive-trace] stored",ve,Qe.length);' + (readback ? 'a(`${ge.handle.pluginId}:${ge.instanceId}`,Qe,!1);' : "") + "if(Ve=await S.open(ve,");
    insert("P=async H=>{if(_)return{kind:", 'P=async H=>{const recorded=globalThis.__drawStoredDemoArchive;if(recorded){const diff=recorded.findIndex((byte,index)=>byte!==E[index]);console.info("[archive-trace] readback",JSON.stringify({bytes:E.length,diff,exact:_,pair:Object.fromEntries(Object.entries(T).map(([key,value])=>[key,value?.length])),storedPair:Object.fromEntries(Object.entries(Ul(recorded)).map(([key,value])=>[key,value?.length]))}));}if(_)return{kind:');
    if (libraryOnly) insert("if(b.hostMode||re===null||Ie===null||pe===null||he===null)return;", "return;if(b.hostMode||re===null||Ie===null||pe===null||he===null)return;");
    if (liveProgram) insert("current:()=>M===ve&&(ve.currentProgram?.(je,Xe,Pe)??!0)", "current:()=>M!==null&&(M.currentProgram?.(je,Xe,Pe)??M===ve)");
    await route.fulfill({ response, body });
  });
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "draw", undefined, { timeout: 90000 });
  await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 30000 });
  await page.reload({ waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "draw", undefined, { timeout: 90000 });
  await page.locator('[id="playground.navbar.fixture"]').click();
  await page.getByRole("option", { name: "Demo", exact: true }).click();
  const cover = page.locator("[data-semio-document-switch],[data-semio-browser-recovery]");
  await cover.first().waitFor({ state: "hidden", timeout: 15000 });
  const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  if (!await status.isVisible()) await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click();
  await page.waitForFunction(() => /[1-9]\d* layers?/.test(document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent ?? ""), undefined, { timeout: 12000 });
  console.log("[archive-trace] demo", await status.innerText());
} finally {
  await browser.close();
}
