import { createServer } from "vite";
import { chromium } from "playwright";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import path from "node:path";
import { readdir, readFile } from "node:fs/promises";
const root = process.cwd();
const ticket = path.dirname(fileURLToPath(import.meta.url));
const videoData=(await readFile(path.join(root,"🧰️framework/🔨️modules/🖼️assets/🪧️logos/🎞️animation/🎬️animation.mp4"))).toString("base64");
const stylesDir = process.env.NOTE_PREVIEW_STYLES_DIR ?? path.resolve(root,"../note.semio-tech.com/🧶️bundles");
const styles = await readdir(stylesDir);
const css = Object.fromEntries(["renderer","host"].map(kind=>{ const name=styles.find(value=>value.includes(kind+"-styles-") && value.endsWith(".css")); if(!name) throw Error(`Missing ${kind} stylesheet in ${stylesDir}`); return [kind,path.join(stylesDir,name)]; }));
const relative = path.relative(root, path.join(ticket,"🧪️preview-browser.html")).split(path.sep).join("/");
const server = await createServer({ configFile: false, root, plugins:[{name:"fixture-styles",configureServer(server){server.middlewares.use(async (req,res,next)=>{const kind = req.url === "/__preview_styles__/renderer.css" ? "renderer" : req.url === "/__preview_styles__/host.css" ? "host" : null; if(!kind)return next(); try { res.setHeader("content-type","text/css");res.end(await readFile(css[kind])); } catch(error) { next(error); }});}}], cacheDir:path.join(ticket,"🗑️generated","vite-preview"), logLevel:"error", server:{ host:"127.0.0.1", port:0, strictPort:false, watch:{ignored:"**/*"}, fs:{allow:[root]} }, optimizeDeps:{entries:[path.join(ticket,"🧪️preview-browser.html")] } });
let browser;
try {
  await server.listen();
  const address=server.httpServer.address();
  const base='http://127.0.0.1:'+address.port+'/'+encodeURI(relative);
  browser=await chromium.launch({headless:true,args:['--disable-dev-shm-usage']});
  {
    const page=await browser.newPage();await page.setContent('<div id="native" tabindex="0" style="height:70px;overflow:auto">'+Array.from({length:20},(_,i)=>'<div style="height:30px">Row '+i+'</div>').join('')+'</div>');
    const native=page.locator('#native');await native.focus();await page.keyboard.press('End');await page.waitForTimeout(500);const end=await native.evaluate(e=>e.scrollTop);await page.keyboard.press('ArrowUp');await page.waitForTimeout(500);const up=await native.evaluate(e=>e.scrollTop);console.log(JSON.stringify({mode:'native-control',end,up}));await page.close();
  }
  for(const zoom of [1,0.6,1.4]) {
    const context=await browser.newContext({viewport:{width:800,height:600},locale:'en-US'});
    const page=await context.newPage(); const errors=[]; page.on('pageerror',error=>errors.push(String(error)));
    await page.addInitScript(value=>{globalThis.fixtureAssetData=value},videoData);await page.goto(base+'?mode=locked&zoom='+zoom,{waitUntil:'networkidle',timeout:45000});
    const region=page.getByRole('region',{name:'Scroll table: Schedule'}); await region.waitFor({timeout:15000});
    const bounds=await region.evaluate(e=>({height:e.clientHeight,total:e.scrollHeight,overflow:getComputedStyle(e).overflowY,touch:getComputedStyle(e).touchAction,cellTouch:getComputedStyle(e.querySelector('td')).touchAction}));
    assert(bounds.total>bounds.height,JSON.stringify(bounds)); assert.equal(bounds.overflow,'auto'); assert.equal(bounds.touch,'pan-x pan-y'); assert.equal(bounds.cellTouch,'auto');
    await region.focus(); await page.keyboard.press('End'); await page.waitForFunction(() => { const e=document.querySelector('[data-ink-table-scroll]'); return e && e.scrollTop >= e.scrollHeight-e.clientHeight-1; }, null, {timeout:3000}).catch(async error => { console.log('end-failure',JSON.stringify(await region.evaluate(e=>({top:e.scrollTop,max:e.scrollHeight-e.clientHeight,focus:document.activeElement===e,rect:e.getBoundingClientRect().toJSON()})))); throw error; }); const keyboard=await region.evaluate(e=>e.scrollTop); const lastVisible=await region.evaluate(e=>{ const cell=e.querySelector('tbody tr:last-child td'), r=e.getBoundingClientRect(), c=cell.getBoundingClientRect();return c.bottom<=r.bottom+1 && c.top>=r.top-1; }); assert(lastVisible,'last row not visible'); await page.waitForTimeout(500); await page.keyboard.press('ArrowUp'); await page.waitForFunction(previous => document.querySelector('[data-ink-table-scroll]').scrollTop < previous-1, keyboard, {timeout:3000});
    await page.waitForTimeout(500); await region.evaluate(e=>{e.scrollTop=0}); await page.waitForFunction(() => document.querySelector('[data-ink-table-scroll]').scrollTop <= 1, null, {timeout:3000}); await region.hover(); await page.mouse.wheel(0,160); await page.waitForFunction(() => document.querySelector('[data-ink-table-scroll]').scrollTop > 0, null, {timeout:3000}); const wheel=await region.evaluate(e=>e.scrollTop); assert(wheel>0,'wheel failed');
    const actions=await page.evaluate(()=>globalThis.fixtureActions); assert(!actions.some(a=>a.action==='inkApplyEvents'||a.action==='setCamera'),JSON.stringify(actions)); assert.deepEqual(errors,[]);
    console.log(JSON.stringify({mode:'locked',zoom,bounds,keyboard,wheel,lastVisible})); await context.close();
  }
  {
    const context=await browser.newContext({viewport:{width:390,height:844},isMobile:true,hasTouch:true,deviceScaleFactor:1,locale:'en-US'}); const page=await context.newPage();
    await page.addInitScript(value=>{globalThis.fixtureAssetData=value},videoData);await page.goto(base+'?mode=readonly&zoom=1',{waitUntil:'networkidle',timeout:45000}); const region=page.getByRole('region',{name:'Scroll table: Schedule'}); await region.waitFor(); const box=await region.boundingBox(); assert(box);
    const client=await context.newCDPSession(page); const x=box.x+box.width/2, y=box.y+box.height-8;
    for(let n=0;n<24;n++){
      await client.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x,y}]});
      for(let i=1;i<=5;i++){await client.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x,y:y-i*8}]});await page.waitForTimeout(8)}
      await client.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]}); await page.waitForTimeout(35);
      if(await region.evaluate(e=>e.scrollTop>=e.scrollHeight-e.clientHeight-1))break;
    }
    const mobile=await region.evaluate(e=>({scroll:e.scrollTop,max:e.scrollHeight-e.clientHeight,lastVisible:(()=>{const r=e.getBoundingClientRect(),c=e.querySelector('tbody tr:last-child td').getBoundingClientRect();return c.bottom<=r.bottom+1 && c.top>=r.top-1})()})); assert(mobile.scroll>=mobile.max-1,'touch did not reach end '+JSON.stringify(mobile)); assert(mobile.lastVisible,'last row not visible after touch');
    const actions=await page.evaluate(()=>globalThis.fixtureActions); assert(!actions.some(a=>a.action==='inkApplyEvents'||a.action==='setCamera'),JSON.stringify(actions)); console.log(JSON.stringify({mode:'readonly-mobile',...mobile})); await context.close();
  }
  {
    const context=await browser.newContext({viewport:{width:900,height:600},acceptDownloads:true});const page=await context.newPage();await page.addInitScript(value=>{globalThis.fixtureAssetData=value},videoData);await page.goto(base+'?mode=readonly',{waitUntil:'networkidle',timeout:45000});
    const world=page.locator('[data-ink-world]'); const before=await world.evaluate(e=>getComputedStyle(e).transform); await page.mouse.move(800,500); await page.mouse.wheel(0,120); await page.waitForTimeout(200); const after=await world.evaluate(e=>getComputedStyle(e).transform); assert.notEqual(after,before,'read-only canvas wheel did not pan'); await page.evaluate(()=>globalThis.fixtureRerender()); await page.waitForTimeout(200); assert.equal(await world.evaluate(e=>getComputedStyle(e).transform),after); console.log(JSON.stringify({mode:'readonly-wheel-zoom',before,after}));
    const audio=page.getByLabel('Audio: track'); await audio.waitFor(); assert.equal(await audio.evaluate(e=>e.controls),true);
    const play=await audio.evaluate(async e=>{e.muted=true;try{await e.play();return 'playing'}catch(error){return String(error)}});assert.equal(play,'playing');
    const button=page.getByRole('button',{name:'Download attachment'});assert(await button.isEnabled());const waiting=page.waitForEvent('download',{timeout:10000});await button.click();const download=await waiting;assert.equal(download.suggestedFilename(),'board-data.bin');let bytes=[];for await(const chunk of await download.createReadStream())bytes.push(...chunk);assert.deepEqual(bytes,[0,1,2,255]);
    assert(await page.getByRole('button',{name:'Caption'}).isDisabled()); const actions=await page.evaluate(()=>globalThis.fixtureActions);assert(!actions.some(a=>a.action==='inkApplyEvents'||a.action==='setCamera'));console.log(JSON.stringify({mode:'readonly-media',play,download:bytes.length}));await context.close();
  }
} finally { await browser?.close(); await server.close(); }
