/** 🌐️ Exercises a forced Draw takeover against an exact served Pages manifest. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { captureDrawRecoveryFileV1, forceUnresponsiveDrawOwnerV1, observeUnavailableDrawCustodyV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🤝️forced-copy.mjs";
import { parseReleaseManifestV1, validatePreviewBaselinePinV1, validateReleasePinV1, verifyDrawReleaseEntryV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔒️release-pin.mjs";

import { BROWSER_DOCUMENT_FILE_V1, browserLibraryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";

const [origin, kind, version, manifestSha256] = process.argv.slice(2);
assert(origin && ["release", "preview"].includes(kind) && /^[a-f0-9]{64}$/u.test(version) && /^[a-f0-9]{64}$/u.test(manifestSha256), "origin, manifest kind, version and manifest SHA-256 are required");
const url = new URL(origin); url.searchParams.set("plugin", "draw"); url.searchParams.set("lang", "en");
const manifestUrl = new URL("semio-release.json", url).href, pin = { version, manifestSha256 };
const manifestResponse = await fetch(manifestUrl); assert(manifestResponse.ok);
const manifest = parseReleaseManifestV1(await manifestResponse.arrayBuffer(), manifestSha256);
const validate = kind === "release" ? validateReleasePinV1 : validatePreviewBaselinePinV1; validate(manifest, pin);
process.env.PLAYWRIGHT_BROWSERS_PATH = join(process.cwd(), ".🧬semio", "🦑️repo", "⚡️cache", "tools", "ms-playwright");
const { chromium } = await import("playwright");
const browser = await chromium.launch({channel:"chromium",args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
const context = await browser.newContext({locale:"en",viewport:{width:1440,height:900}});
const errors = [], first = await context.newPage();
await first.addInitScript(forceUnresponsiveDrawOwnerV1);
await first.addInitScript(captureDrawRecoveryFileV1);
const custodyPrefix = "semio-local-documents-custody:";
await first.addInitScript(observeUnavailableDrawCustodyV1, custodyPrefix);
const navigate = async page => {
  const entryUrl = new URL(manifest.entry, url).href;
  const [response,entry] = await Promise.all([page.waitForResponse(r=>r.url()===manifestUrl,{timeout:90000}), page.waitForResponse(r=>r.url()===entryUrl,{timeout:90000}), page.goto(url.href,{waitUntil:"domcontentloaded",timeout:60000})]);
  assert(response.ok() && response.request().redirectedFrom()===null); validate(parseReleaseManifestV1(await response.body(),manifestSha256),pin);
  if(kind === "release") await verifyDrawReleaseEntryV1(entry,url,manifest);
  else assert.equal(createHash("sha256").update(await entry.body()).digest("hex"),manifest.files.find(file=>file.path===manifest.entry).sha256);
  await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:90000});
  assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),"draw");
};
const state = (page,name) => page.locator('[data-semio-save-state="'+name+'"]').first().waitFor({state:"visible",timeout:90000});
const canvas = page => page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
const count = async (page,n) => {
  const status=page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  if(!await status.isVisible())await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click({timeout:15000});
  await page.waitForFunction(n=>{const m=document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent?.match(/(\d+) layers?/);return m&&Number(m[1])===n;},n,{timeout:60000});
};
const rectangle = async (page, from, to) => {
  const surface=page.locator('[data-surface-role="editor"] [data-drawing-surface]').first();await surface.focus();await page.keyboard.press("r");
  const box=await canvas(page).boundingBox();assert(box);const point=p=>[box.x+box.width*p[0],box.y+box.height*p[1]];
  await page.mouse.move(...point(from));await page.mouse.down();try{await page.mouse.move(...point(to),{steps:12});}finally{await page.mouse.up();}
};
try {
  first.on("pageerror",error=>errors.push(String(error))); await first.routeWebSocket(address=>address.host===url.host&&address.searchParams.has("token"),()=>undefined);
  await navigate(first); console.log("first-ready"); await canvas(first).waitFor({state:"visible",timeout:90000});
  await rectangle(first,[.28,.30],[.43,.50]); console.log("first-drawn"); await count(first,1); console.log("first-counted");
  await first.evaluate(async()=>{const pending=[];window.dispatchEvent(new CustomEvent("semio:before-update",{detail:{waitUntil:promise=>pending.push(promise)}}));if(!pending.length)throw Error("save barrier missing");await Promise.all(pending);});
  await state(first,"saved");console.log("first-saved");
  const second=await context.newPage();second.on("pageerror",error=>errors.push(String(error)));await second.routeWebSocket(address=>address.host===url.host&&address.searchParams.has("token"),()=>undefined);
  await navigate(second);console.log("second-ready");await state(second,"browser-follower");console.log("second-follower");
  const held = await first.evaluate(async()=>{ const snapshot=await navigator.locks.query(); return snapshot.held.map(lock=>lock.name).filter(name=>name.startsWith("semio-local-documents:") && !name.includes("-custody")); });
  assert.equal(held.length,1,"The first editor owns one real writer lock");
  const id = held[0].slice("semio-local-documents:".length), custody = custodyPrefix + id;
  const blocker=await context.newPage();await blocker.goto(manifestUrl);
  await blocker.evaluate(name=>new Promise((resolve,reject)=>{navigator.locks.request(name,()=>{resolve();return new Promise(done=>{window.__releaseCustody=done;});}).catch(reject);}),custody);
  await rectangle(first,[.57,.30],[.72,.50]);await count(first,2);
  await first.evaluate(()=>window.dispatchEvent(new CustomEvent("semio:before-update",{detail:{waitUntil:promise=>Promise.resolve(promise).catch(()=>{})}})));
  try {
    await first.waitForFunction(name => (window.__drawCustodyRefusals?.get(name) ?? 0) > 0, custody, { timeout: 30000 });
  } catch (error) {
    console.log("dirty-observation", await first.evaluate(async name => ({
      state: document.querySelector("[data-semio-save-state]")?.getAttribute("data-semio-save-state"),
      refused: window.__drawCustodyRefusals?.get(name) ?? 0,
      locks: await navigator.locks.query(),
    }), custody));
    throw error;
  }
  console.log("dirty-held", await first.locator('[data-semio-save-state]').first().getAttribute("data-semio-save-state"));
  await second.locator('[data-semio-save-state="browser-follower"] button').first().click({timeout:15000});
  await first.waitForFunction(()=>window.__drawForcedAsks>0,undefined,{timeout:60000});
  await state(first,"lost");console.log("ownership-lost");await canvas(second).waitFor({state:"visible",timeout:90000});await count(second,1);
  await blocker.evaluate(()=>window.__releaseCustody());
  await blocker.close();
  await first.bringToFront();
  const saveRecovery = first.getByRole("button", { name: "Save as file", exact: true });
  await saveRecovery.press("Enter", { timeout: 15000 });
  await first.waitForFunction(() => window.__drawRecoveryFile?.file instanceof Blob, undefined, { timeout: 30000 });
  const portable = await first.evaluate(async () => {
    const { name, file } = window.__drawRecoveryFile;
    if (file.size > 2 * 1024 * 1024) throw Error("The two-shape fixture exceeded its portable file budget");
    return { name, mime: file.type, bytes: Array.from(new Uint8Array(await file.arrayBuffer())) };
  });
  assert(portable.name.endsWith(BROWSER_DOCUMENT_FILE_V1.extension));
  assert.equal(portable.mime, BROWSER_DOCUMENT_FILE_V1.mime);
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const locks = { request: (name, options, call) => call({ name, mode: options.mode }) };
  const library = browserLibraryV1(store, {}, () => "recovery-probe", locks);
  const recoveredId = await library.open(Uint8Array.from(portable.bytes));
  const recovered = await store.read(recoveredId);
  assert(recovered?.bytes.length > 0, "The portable file contains an openable recovery archive");
  assert.deepEqual(await store.references(recoveredId), [], "The two-shape fixture has no external images");
  await state(first, "lost");
  await first.waitForFunction(() => document.querySelector('[data-semio-save-state="lost"]')?.getAttribute("aria-busy") === "false", undefined, { timeout: 15000 });
  assert.equal(await saveRecovery.evaluate(button => button === document.activeElement), true, "Returning from the portable save leaves keyboard focus on Save as file");
  await count(second, 1);
  await first.getByRole("button",{name:"Open as a copy",exact:true}).click({timeout:15000});
  await first.waitForFunction(()=>document.querySelector('[data-semio-save-state="lost"]')===null,undefined,{timeout:30000});
  await count(first,2);await state(first,"saved");
  await navigate(first);await canvas(first).waitFor({state:"visible",timeout:90000});await count(first,2);
  await count(second,1);assert.deepEqual(errors,[]);
  console.log(JSON.stringify({kind,version,originalLayers:1,recoveredLayers:2,recoveredAfterReload:true,heldRealCustodyLock:true,portableRecoveryBytes:portable.bytes.length}));
} finally { await context.close();await browser.close(); }
