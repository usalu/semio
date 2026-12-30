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
const relative = path.relative(root, path.join(ticket,"🧪️table-tab-host.html")).split(path.sep).join("/");
const server = await createServer({ configFile: false, root, plugins:[{name:"fixture-styles",configureServer(server){server.middlewares.use(async (req,res,next)=>{const kind = req.url === "/__preview_styles__/renderer.css" ? "renderer" : req.url === "/__preview_styles__/host.css" ? "host" : null; if(!kind)return next(); try { res.setHeader("content-type","text/css");res.end(await readFile(css[kind])); } catch(error) { next(error); }});}}], cacheDir:path.join(ticket,"🗑️generated","vite-table-tab-host"), logLevel:"error", server:{ host:"127.0.0.1", port:0, strictPort:false, watch:{ignored:"**/*"}, fs:{allow:[root]} }, optimizeDeps:{entries:[path.join(ticket,"🧪️table-tab-host.html")] } });
let browser;try{await server.listen();const base='http://127.0.0.1:'+server.httpServer.address().port+'/'+encodeURI(relative);browser=await chromium.launch({headless:true,args:['--disable-dev-shm-usage']});
async function trial(mode,selector,key,oracle){const context=await browser.newContext({viewport:{width:800,height:600},locale:'en-US'}),page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(String(e)));await page.goto(base,{waitUntil:'networkidle',timeout:45000});await page.locator(selector).dblclick();const input=page.locator('#ink-table-cell-editor');await input.waitFor();await input.fill('changed');if(oracle)await input.evaluate(e=>{e.addEventListener('keydown',event=>event.stopPropagation(),{capture:true,once:true});e.addEventListener('focusout',event=>event.stopPropagation(),{capture:true,once:true})});await page.keyboard.press(key);await page.waitForTimeout(100);const focus=await page.evaluate(()=>({tag:document.activeElement?.tagName,id:document.activeElement?.id,aria:document.activeElement?.getAttribute('aria-label'),role:document.activeElement?.getAttribute('role')}));const edits=await page.evaluate(()=>globalThis.tableActions.filter(a=>a.action==='inkApplyEvents'));const remaining=await input.count();assert.deepEqual(errors,[]);await context.close();return {focus,edits:edits.length,remaining}}
for(const [mode,selector,key] of [['first','thead th:first-child','Shift+Tab'],['last','tbody tr:last-child td:last-child','Tab']]){const oracle=await trial(mode,selector,key,true),actual=await trial(mode,selector,key,false);console.log(JSON.stringify({mode,key,oracle,actual}));assert.deepEqual(actual.focus,oracle.focus);assert.notEqual(actual.focus.tag,'BODY');assert.equal(actual.edits,1);assert.equal(actual.remaining,0)}
}finally{await browser?.close();await server.close()}
