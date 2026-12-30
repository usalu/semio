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
const server = await createServer({ configFile: false, root, plugins:[{name:"fixture-styles",configureServer(server){server.middlewares.use(async (req,res,next)=>{const kind = req.url === "/__preview_styles__/renderer.css" ? "renderer" : req.url === "/__preview_styles__/host.css" ? "host" : null; if(!kind)return next(); try { res.setHeader("content-type","text/css");res.end(await readFile(css[kind])); } catch(error) { next(error); }});}}], cacheDir:path.join(ticket,"🗑️generated","vite-viewer-focus"), logLevel:"error", server:{ host:"127.0.0.1", port:0, strictPort:false, watch:{ignored:"**/*"}, fs:{allow:[root]} }, optimizeDeps:{entries:[path.join(ticket,"🧪️preview-browser.html")] } });
const engines={chromium,firefox,webkit};
const selected=process.env.NOTE_PREVIEW_ENGINE ?? 'chromium';
if(!(selected in engines))throw Error('Unknown browser '+selected);
const engine=engines[selected];
if(!existsSync(engine.executablePath())){console.log(JSON.stringify({engine:selected,status:'not-installed'}));process.exit(0)}
const results=[];let browser;
const browserTemp=path.join(ticket,"🗑️generated","viewer-focus-tmp");await mkdir(browserTemp,{recursive:true});process.env.TMPDIR=browserTemp;
const isolatedRoot=selected==="firefox" && process.platform==="darwin" ? await mkdtemp(path.join(browserTemp,"firefox-")) : undefined;
const isolatedHome=isolatedRoot ? path.join(isolatedRoot,"home") : undefined;if(isolatedHome)await mkdir(isolatedHome);
async function check(name,run){try{const detail=await run();results.push({name,status:'pass'});console.log(JSON.stringify({engine:selected,name,status:'pass',detail}));}catch(error){results.push({name,status:'fail'});console.log(JSON.stringify({engine:selected,name,status:'fail',error:String(error)}));}}
const labels={en:'Tab moves between blocks. Use arrow keys or drag to pan. Plus and minus zoom. 1 shows all content.',de:'Mit der Tabulatortaste zwischen Blöcken wechseln. Zum Verschieben die Pfeiltasten verwenden oder die Ansicht ziehen. Plus und Minus ändern den Zoom. 1 zeigt den gesamten Inhalt.'};
try{
 browser=await engine.launch({headless:true,...(selected==='chromium'?{args:['--disable-dev-shm-usage']}:{}),...(isolatedHome?{env:{...process.env,CFFIXED_USER_HOME:isolatedHome}}:{})});await server.listen();
 const base='http://127.0.0.1:'+server.httpServer.address().port+'/'+encodeURI(relative);
 {
  const context=await browser.newContext({viewport:{width:800,height:600}}),page=await context.newPage();
  await page.setContent('<div id="plain-wrapper" tabindex="0"><button type="button">Download attachment</button><audio controls aria-label="Audio: track"></audio></div>');
  const wrapper=page.locator('#plain-wrapper');const sample=async key=>{await wrapper.focus();await page.keyboard.press(key);await page.waitForTimeout(100);return page.evaluate(()=>({tag:document.activeElement?.tagName,label:document.activeElement?.getAttribute('aria-label'),text:document.activeElement?.textContent?.trim()}))};
  const normal=await sample('Tab'),alt=await sample('Alt+Tab');console.log(JSON.stringify({engine:selected,observation:'plain-native-tab',normal,alt}));await context.close();
 }
 for(const language of ['en','de']){
  const context=await browser.newContext({viewport:{width:800,height:600},locale:language});const page=await context.newPage();await page.addInitScript(value=>{globalThis.fixtureAssetData=value},videoData);
  await check('viewer-focus-'+language,async()=>{
   await page.goto(base+'?mode=focus&lang='+language,{waitUntil:'networkidle',timeout:45000});const canvas=page.locator('[data-surface-id="surface"]');await canvas.waitFor();
   const desc=await canvas.evaluate(e=>(e.getAttribute('aria-describedby')??'').split(/\s+/).map(id=>document.getElementById(id)?.textContent??'').join(' ').trim());assert.equal(desc,labels[language]);
   const first=page.locator('[data-ink-block-id="viewer-visible"]'),far=page.locator('[data-ink-block-id="viewer-far"]');assert.equal(await first.count(),1);assert.equal(await far.count(),0,'far block must be culled before navigation');
   await canvas.focus();for(const [key,expected] of [['Tab','viewer-visible'],['Control+ArrowRight','viewer-far'],['Shift+Tab','viewer-visible'],['Meta+ArrowRight','viewer-far'],['Shift+Tab','viewer-visible']]){await page.keyboard.press(key);await page.waitForFunction(id=>document.activeElement?.getAttribute('data-ink-block-id')===id,expected,{timeout:5000});}
   const actions=await page.evaluate(()=>globalThis.fixtureActions);assert.deepEqual(actions,[]);return {description:desc,initialFarMounted:false,finalFocus:'viewer-visible',actions:actions.length};
  });await context.close();
 }
 {
  const context=await browser.newContext({viewport:{width:800,height:600},locale:'en'});const page=await context.newPage();await page.addInitScript(value=>{globalThis.fixtureAssetData=value},videoData);
  await check('viewer-media-tab-routing',async()=>{
   await page.goto(base+'?mode=focus-media&lang=en',{waitUntil:'networkidle',timeout:45000});const canvas=page.locator('[data-surface-id="surface"]');await canvas.waitFor();const first=page.locator('[data-ink-block-id="viewer-visible"]');assert.equal(await page.locator('[data-ink-block-id="viewer-far"]').count(),0);
   await canvas.focus();await page.keyboard.press('Tab');await page.waitForFunction(()=>document.activeElement?.getAttribute('data-ink-block-id')==='viewer-visible',null,{timeout:5000});await page.keyboard.press('Tab');await page.waitForTimeout(300);
   const focus=await page.evaluate(()=>{const e=document.activeElement,owner=document.querySelector('[data-ink-block-id="viewer-visible"]');return {tag:e?.tagName,block:e?.getAttribute('data-ink-block-id'),label:e?.getAttribute('aria-label'),descendant:!!owner&&owner.contains(e)&&e!==owner,active:e?.outerHTML.slice(0,320)}});console.log(JSON.stringify({engine:selected,observation:'second-tab',focus}));assert(focus.descendant,JSON.stringify(focus));if(selected==='webkit'){assert.equal(focus.tag,'AUDIO');assert(await page.getByLabel('Audio: track').evaluate(e=>e===document.activeElement))}else{assert.equal(focus.tag,'BUTTON');assert(await page.getByRole('button',{name:'Download attachment'}).evaluate(e=>e===document.activeElement))}await first.focus();await page.keyboard.press('Alt+Tab');await page.waitForTimeout(100);const alt=await page.evaluate(()=>({tag:document.activeElement?.tagName,label:document.activeElement?.getAttribute('aria-label'),text:document.activeElement?.textContent?.trim().slice(0,100)}));console.log(JSON.stringify({engine:selected,observation:'viewer-alt-tab',alt}));assert.deepEqual(await page.evaluate(()=>globalThis.fixtureActions),[]);return {normal:focus,alt};
  });await context.close();
 }
}finally{await browser?.close();await server.close();if(isolatedHome)execFileSync('/bin/chmod',['-R','-P','-N',isolatedHome]);if(isolatedRoot)await rm(isolatedRoot,{recursive:true,force:true})}
if(results.some(row=>row.status==='fail'))process.exitCode=1;
