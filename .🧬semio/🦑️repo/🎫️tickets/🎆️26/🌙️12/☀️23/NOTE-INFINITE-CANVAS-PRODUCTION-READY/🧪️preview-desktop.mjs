import { createServer } from "vite";
import { chromium, firefox, webkit } from "playwright";
import { existsSync } from "node:fs";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import path from "node:path";
import { mkdir, mkdtemp, readdir, readFile, rm } from "node:fs/promises";
import { execFileSync } from "node:child_process";
const root = process.cwd();
const ticket = path.dirname(fileURLToPath(import.meta.url));
const videoData=(await readFile(path.join(root,"🧰️framework/🔨️modules/🖼️assets/🪧️logos/🎞️animation/🎬️animation.mp4"))).toString("base64");
const stylesDir = process.env.NOTE_PREVIEW_STYLES_DIR ?? path.resolve(root,"../note.semio-tech.com/🧶️bundles");
const styles = await readdir(stylesDir);
const css = Object.fromEntries(["renderer","host"].map(kind=>{ const name=styles.find(value=>value.includes(kind+"-styles-") && value.endsWith(".css")); if(!name) throw Error(`Missing ${kind} stylesheet in ${stylesDir}`); return [kind,path.join(stylesDir,name)]; }));
const relative = path.relative(root, path.join(ticket,"🧪️preview-browser.html")).split(path.sep).join("/");
const server = await createServer({ configFile: false, root, plugins:[{name:"fixture-styles",configureServer(server){server.middlewares.use(async (req,res,next)=>{const kind = req.url === "/__preview_styles__/renderer.css" ? "renderer" : req.url === "/__preview_styles__/host.css" ? "host" : null; if(!kind)return next(); try { res.setHeader("content-type","text/css");res.end(await readFile(css[kind])); } catch(error) { next(error); }});}}], cacheDir:path.join(ticket,"🗑️generated","vite-preview"), logLevel:"error", server:{ host:"127.0.0.1", port:0, strictPort:false, watch:{ignored:"**/*"}, fs:{allow:[root]} }, optimizeDeps:{entries:[path.join(ticket,"🧪️preview-browser.html")] } });
const engines={chromium,firefox,webkit};
const selected=process.env.NOTE_PREVIEW_ENGINE ?? 'chromium';
if(!(selected in engines))throw Error('Unknown browser '+selected);
const engine=engines[selected];
if(!existsSync(engine.executablePath())){console.log(JSON.stringify({engine:selected,status:'not-installed'}));process.exit(0)}
const results=[]; let browser;
const browserTemp=path.join(ticket,"🗑️generated","browser-tmp");await mkdir(browserTemp,{recursive:true});process.env.TMPDIR=browserTemp;
const isolatedRoot=selected==="firefox" && process.platform==="darwin" ? await mkdtemp(path.join(browserTemp,"firefox-")) : undefined;
const isolatedHome=isolatedRoot ? path.join(isolatedRoot,"home") : undefined;
if(isolatedHome)await mkdir(isolatedHome);
async function check(name, run){try{const detail=await run();results.push({name,status:'pass',detail});console.log(JSON.stringify({engine:selected,name,status:'pass',detail}));}catch(error){results.push({name,status:'fail',error:String(error)});console.log(JSON.stringify({engine:selected,name,status:'fail',error:String(error)}));}}
const settle = region => region.evaluate(e=>new Promise(resolve=>{let last=e.scrollTop, stable=0, started=performance.now();function frame(){const now=e.scrollTop;stable=Math.abs(now-last)<0.1?stable+1:0;last=now;if(stable>=20||performance.now()-started>3000)resolve();else requestAnimationFrame(frame)}requestAnimationFrame(frame)}));
try {
  browser=await engine.launch({headless:true,...(selected==='chromium'?{args:['--disable-dev-shm-usage']}: {}),...(isolatedHome?{env:{...process.env,CFFIXED_USER_HOME:isolatedHome}}:{})});
  await server.listen();
  const base='http://127.0.0.1:'+server.httpServer.address().port+'/'+encodeURI(relative);
  {
    const page=await browser.newPage();await page.setContent('<div id="native" tabindex="0" style="height:70px;overflow:auto">'+Array.from({length:20},(_,i)=>'<div style="height:30px">Row '+i+'</div>').join('')+'</div>');
    await check('native-keyboard-control',async()=>{const el=page.locator('#native');await el.focus();await page.keyboard.press('End');await page.waitForTimeout(500);const end=await el.evaluate(e=>e.scrollTop);await page.keyboard.press('ArrowUp');await page.waitForTimeout(500);return {end,up:await el.evaluate(e=>e.scrollTop)}});await page.close();
  }
  for(const zoom of [1,0.6,1.4]) {
    const context=await browser.newContext({viewport:{width:800,height:600},locale:'en-US'}); const page=await context.newPage();
    await page.addInitScript(value=>{globalThis.fixtureAssetData=value},videoData);await page.goto(base+'?mode=locked&zoom='+zoom,{waitUntil:'networkidle',timeout:45000});
    const region=page.getByRole('region',{name:'Scroll table: Schedule'});await region.waitFor({timeout:15000});
    await check('locked-keyboard-'+zoom,async()=>{
      const bounds=await region.evaluate(e=>({height:e.clientHeight,total:e.scrollHeight,overflow:getComputedStyle(e).overflowY}));assert(bounds.total>bounds.height,JSON.stringify(bounds));assert.equal(bounds.overflow,'auto');
      await region.focus();await page.keyboard.press('End');await page.waitForTimeout(500);let method='End';
      if(!(await region.evaluate(e=>e.scrollTop>=e.scrollHeight-e.clientHeight-1))){method='ArrowDown';for(let i=0;i<36;i++){await page.keyboard.press('ArrowDown');await page.waitForTimeout(100);if(await region.evaluate(e=>e.scrollTop>=e.scrollHeight-e.clientHeight-1))break;}}
      const bottom=await region.evaluate(e=>({top:e.scrollTop,max:e.scrollHeight-e.clientHeight,visible:(()=>{const r=e.getBoundingClientRect(),c=e.querySelector('tbody tr:last-child td').getBoundingClientRect();return c.bottom<=r.bottom+1 && c.top>=r.top-1})()}));assert(bottom.top>=bottom.max-1,JSON.stringify({method,bottom}));await settle(region);assert(bottom.visible,JSON.stringify(bottom));
      await region.evaluate(e=>{e.scrollTop=(e.scrollHeight-e.clientHeight)/2});await settle(region);const midpoint=await region.evaluate(e=>e.scrollTop);const focusBefore=await region.evaluate(e=>document.activeElement===e);await page.evaluate(()=>{window.keyAudit=[];document.addEventListener('keydown',e=>setTimeout(()=>window.keyAudit.push({key:e.key,prevented:e.defaultPrevented}),0),true)});await page.keyboard.press('ArrowUp');await page.waitForTimeout(500);const after=await region.evaluate(e=>({top:e.scrollTop,focus:document.activeElement===e}));const keyAudit=await page.evaluate(()=>window.keyAudit);assert(after.top<midpoint-1,JSON.stringify({focusBefore,midpoint,after,keyAudit}));return {bounds,bottom,method,midpoint,after,keyAudit};
    });
    if(zoom===1)await check('cloned-table-native-arrow',async()=>{
      await region.evaluate(original=>{const shell=document.createElement('div');shell.id='native-clone';shell.style.cssText='position:fixed;left:300px;top:450px;width:220px;height:68px;overflow:hidden;transform:translate(0px,0px);contain:layout paint style';const clone=original.cloneNode(true);clone.style.width='100%';clone.style.height='100%';shell.append(clone);document.body.append(shell)});
      const clone=page.locator('#native-clone [data-ink-table-scroll]'),observed=[];
      try{for(let i=0;i<5;i++){await clone.focus();await clone.evaluate(e=>{e.scrollTop=(e.scrollHeight-e.clientHeight)/2});await settle(clone);const before=await clone.evaluate(e=>e.scrollTop);await page.keyboard.press('ArrowUp');await page.waitForTimeout(500);const after=await clone.evaluate(e=>e.scrollTop);observed.push({before,after})}return observed}finally{await page.locator('#native-clone').evaluate(e=>e.remove())}
    });
    await check('locked-wheel-'+zoom,async()=>{await settle(region);await region.evaluate(e=>{e.scrollTop=0});await page.waitForFunction(()=>document.querySelector('[data-ink-table-scroll]').scrollTop<=1,null,{timeout:3000});await settle(region);await region.hover();await page.mouse.wheel(0,160);await page.waitForFunction(()=>document.querySelector('[data-ink-table-scroll]').scrollTop>1,null,{timeout:3000});await settle(region);const wheel=await region.evaluate(e=>e.scrollTop);const actions=await page.evaluate(()=>globalThis.fixtureActions);assert(!actions.some(a=>a.action==='inkApplyEvents'||a.action==='setCamera'));return {wheel}});
    await context.close();
  }
  {
    const context=await browser.newContext({viewport:{width:900,height:700},acceptDownloads:true});const page=await context.newPage();await page.addInitScript(value=>{globalThis.fixtureAssetData=value},videoData);await page.goto(base+'?mode=readonly',{waitUntil:'networkidle',timeout:45000});
    await check('readonly-camera-rerender',async()=>{const world=page.locator('[data-ink-world]'),before=await world.evaluate(e=>getComputedStyle(e).transform);await page.mouse.move(800,500);await page.mouse.wheel(0,120);await page.waitForFunction(previous=>getComputedStyle(document.querySelector('[data-ink-world]')).transform!==previous,before,{timeout:5000});await page.waitForTimeout(300);const after=await world.evaluate(e=>getComputedStyle(e).transform);await page.evaluate(()=>globalThis.fixtureRerender());await page.waitForTimeout(300);assert.equal(await world.evaluate(e=>getComputedStyle(e).transform),after);const actions=await page.evaluate(()=>globalThis.fixtureActions);assert(!actions.some(a=>a.action==='inkApplyEvents'||a.action==='setCamera'));return {before,after}});
    await check('readonly-video-controls',async()=>{const video=page.getByLabel('Video: preview');await video.waitFor({state:'attached',timeout:3000});const state=await video.evaluate(e=>({controls:e.controls,rect:e.getBoundingClientRect().toJSON(),display:getComputedStyle(e).display,visibility:getComputedStyle(e).visibility}));assert.equal(state.controls,true);assert(state.rect.width>0 && state.rect.height>0 && state.display!=='none' && state.visibility!=='hidden');return state});
    await check('readonly-audio',async()=>{const audio=page.getByLabel('Audio: track');await audio.waitFor({timeout:10000});assert.equal(await audio.evaluate(e=>e.controls),true);const result=await audio.evaluate(async e=>{const support=e.canPlayType('audio/wav');if(!support)return {support,play:'unsupported'};e.muted=true;try{await e.play();return {support,play:'playing'}}catch(error){return {support,play:String(error)}}});if(result.support)assert.equal(result.play,'playing');return result});
    await check('readonly-download',async()=>{const button=page.getByRole('button',{name:'Download attachment'});assert(await button.isEnabled());const waiting=page.waitForEvent('download',{timeout:10000});await button.click();const download=await waiting;assert.equal(download.suggestedFilename(),'board-data.bin');let bytes=[];for await(const chunk of await download.createReadStream())bytes.push(...chunk);assert.deepEqual(bytes,[0,1,2,255]);assert(await page.getByRole('button',{name:'Caption'}).isDisabled());return {filename:download.suggestedFilename(),bytes}});
    await context.close();
  }
} finally {await browser?.close();await server.close();if(isolatedHome)execFileSync("/bin/chmod",["-R","-P","-N",isolatedHome]);if(isolatedRoot)await rm(isolatedRoot,{recursive:true,force:true})}
if(results.some(result=>result.status==='fail'))process.exitCode=1;
