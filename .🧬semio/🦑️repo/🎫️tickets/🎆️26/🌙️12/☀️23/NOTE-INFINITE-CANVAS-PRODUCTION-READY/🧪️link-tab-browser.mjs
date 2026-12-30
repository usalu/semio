import { createServer } from 'vite';
import { chromium, firefox, webkit } from 'playwright';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, rm } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root=process.cwd(),ticket=path.dirname(fileURLToPath(import.meta.url)),entry=path.join(ticket,'🧪️link-tab-browser.html');
const server=await createServer({configFile:false,root,cacheDir:path.join(ticket,'🗑️generated','vite-link-tab'),logLevel:'error',server:{host:'127.0.0.1',port:0,watch:{ignored:'**/*'},fs:{allow:[root]}},optimizeDeps:{entries:[entry]}});
const engines={chromium,firefox,webkit},selected=process.env.NOTE_PREVIEW_ENGINE??'chromium',engine=engines[selected];if(!engine)throw Error('Unknown engine '+selected);if(!existsSync(engine.executablePath()))throw Error('Browser not installed: '+selected);
const temp=path.join(ticket,'🗑️generated','browser-tmp');await mkdir(temp,{recursive:true});process.env.TMPDIR=temp;const isolatedRoot=selected==='firefox'&&process.platform==='darwin'?await mkdtemp(path.join(temp,'firefox-')):undefined;const isolatedHome=isolatedRoot?path.join(isolatedRoot,'home'):undefined;if(isolatedHome)await mkdir(isolatedHome);
let browser;try{await server.listen();const base='http://127.0.0.1:'+server.httpServer.address().port+'/'+encodeURI(path.relative(root,entry).split(path.sep).join('/'));browser=await engine.launch({headless:true,...(selected==='chromium'?{args:['--disable-dev-shm-usage']}:{}),...(isolatedHome?{env:{...process.env,CFFIXED_USER_HOME:isolatedHome}}:{})});console.log(JSON.stringify({engine:selected}));

async function traceActivation(page) {
  await page.evaluate(() => {
    globalThis.activationEvents = [];
    for (const type of ["keydown", "pointerdown", "click"]) document.addEventListener(type, (event) => {
      queueMicrotask(() => globalThis.activationEvents.push({
        type, target: event.target.tagName, text: event.target.textContent,
        trusted: event.isTrusted, defaultPrevented: event.defaultPrevented, detail: event.detail, pointerType: event.pointerType,
      }));
    }, true);
  });
}
if (process.env.NOTE_LINK_NATIVE_CONTROL === "1") {
  const context = await browser.newContext();
  const page = await context.newPage();
  await context.route("https://example.test/**", route => route.fulfill({ status: 200, body: "destination" }));
  await page.goto(base, { waitUntil: "networkidle" });
  await page.evaluate(() => {
    const control = document.createElement("a");
    control.href = "https://example.test/control";
    control.target = "_blank";
    control.tabIndex = 0;
    control.textContent = "native control";
    document.body.append(control);
    control.focus();
  });
  await traceActivation(page);
  const popupPromise = context.waitForEvent("page", { timeout: 5000 }).catch(() => null);
  await page.keyboard.press("Enter");
  const popup = await popupPromise;
  console.log(JSON.stringify({ nativeControl: true, popup: Boolean(popup), events: await page.evaluate(() => globalThis.activationEvents) }));
  await context.close();
}

for(const mode of ["author","reader"]){const context=await browser.newContext(),page=await context.newPage(),errors=[];page.on("pageerror",e=>errors.push(String(e)));await context.route("https://example.test/**",route=>route.fulfill({status:200,body:"destination"}));await page.goto(base+"?mode="+mode,{waitUntil:"networkidle",timeout:45000});const first=page.getByRole("link",{name:"First link"}),second=page.getByRole("link",{name:"Second link"});await first.waitFor();const block=page.locator('[data-ink-block-id="text"]');await block.focus();await page.keyboard.press("Tab");assert(await first.evaluate(e=>document.activeElement===e), "Tab reaches first link from block");await page.keyboard.press("Shift+Tab");assert(await block.evaluate(e=>document.activeElement===e), "Shift+Tab returns from first link to block");await page.keyboard.press("Tab");await page.keyboard.press("Tab");assert(await second.evaluate(e=>document.activeElement===e),"Tab reaches second link");await page.keyboard.press("Shift+Tab");assert(await first.evaluate(e=>document.activeElement===e),"Shift+Tab returns to first link");await traceActivation(page);const popupPromise=context.waitForEvent("page",{timeout:5000}).catch(()=>null);await page.keyboard.press("Enter");const popup=await popupPromise;if(!popup)console.log(JSON.stringify({mode,activationEvents:await page.evaluate(()=>globalThis.activationEvents)}));assert(popup,"Enter opens the destination in a new page");await popup.waitForURL("https://example.test/first");assert.equal(popup.url(),"https://example.test/first");assert.deepEqual(await page.evaluate(()=>globalThis.tableActions.filter(a=>a.action==="inkApplyEvents")),[]);assert.deepEqual(errors,[]);console.log(JSON.stringify({mode,tab:true,shiftTab:true,enter:true,mutations:0}));await context.close()}
}finally{await browser?.close();await server.close();if(isolatedHome)execFileSync("/bin/chmod",["-R","-P","-N",isolatedHome]);if(isolatedRoot)await rm(isolatedRoot,{recursive:true,force:true})}
