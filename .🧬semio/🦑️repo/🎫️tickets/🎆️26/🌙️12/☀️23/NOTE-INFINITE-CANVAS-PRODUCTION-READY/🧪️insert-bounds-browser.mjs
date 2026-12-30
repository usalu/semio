import { createServer } from "vite";
import { chromium } from "playwright";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import path from "node:path";
import { readdir, readFile } from "node:fs/promises";
setTimeout(() => { console.error("chooser probe timed out"); process.exit(1); }, 60000).unref();
const root = process.cwd(), ticket = path.dirname(fileURLToPath(import.meta.url));
const stylesDir = process.env.NOTE_PREVIEW_STYLES_DIR ?? path.resolve(root,"../note.semio-tech.com/🧶️bundles");
const styles = await readdir(stylesDir);
const css = Object.fromEntries(["renderer","host"].map(kind => { const name=styles.find(value=>value.includes(kind+"-styles-") && value.endsWith(".css")); if(!name) throw Error(`Missing ${kind} stylesheet`); return [kind,path.join(stylesDir,name)]; }));
const html=path.join(ticket,"🧪️chooser-browser.html"), relative=path.relative(root,html).split(path.sep).join("/");
const server=await createServer({configFile:false,root,plugins:[{name:"fixture-styles",configureServer(server){server.middlewares.use(async(req,res,next)=>{const kind=req.url==="/__preview_styles__/renderer.css"?"renderer":req.url==="/__preview_styles__/host.css"?"host":null;if(!kind)return next();try{res.setHeader("content-type","text/css");res.end(await readFile(css[kind]));}catch(e){next(e)}})}}],cacheDir:path.join(ticket,"🗑️generated","vite-insert-bounds"),logLevel:"error",server:{host:"127.0.0.1",port:0,strictPort:false,watch:{ignored:"**/*"},fs:{allow:[root]}},optimizeDeps:{entries:[html]}});
let browser;try {
 await server.listen(); browser=await chromium.launch({headless:true,args:["--disable-dev-shm-usage"]});
 const page=await browser.newPage({viewport:{width:180,height:100},locale:"en-US"}),errors=[]; page.on("pageerror",e=>errors.push(String(e)));
 for (const viewport of [{width:180,height:100},{width:180,height:60},{width:800,height:600}]) {
 await page.setViewportSize(viewport); await page.goto("http://127.0.0.1:"+server.httpServer.address().port+"/"+encodeURI(relative),{waitUntil:"networkidle",timeout:45000});
 const canvas=page.locator("[data-surface-id=surface]"); await canvas.waitFor(); await canvas.focus(); await page.keyboard.press("/");
 const menu=page.getByRole("menu",{name:"Insert"}); await menu.waitFor(); await page.keyboard.press("End");
 const boxes=await page.evaluate(()=>{const root=document.querySelector("[data-surface-id=surface]").getBoundingClientRect(),menu=document.querySelector("[data-ink-insert-menu]").getBoundingClientRect(),active=document.activeElement.getBoundingClientRect();return {root:{x:root.x,y:root.y,right:root.right,bottom:root.bottom},menu:{x:menu.x,y:menu.y,right:menu.right,bottom:menu.bottom},active:{x:active.x,y:active.y,right:active.right,bottom:active.bottom},name:document.activeElement.textContent.trim()}});
 console.log(JSON.stringify({viewport,...boxes})); assert.equal(boxes.name,"Choose files"); assert(boxes.menu.x>=boxes.root.x&&boxes.menu.y>=boxes.root.y&&boxes.menu.right<=boxes.root.right&&boxes.menu.bottom<=boxes.root.bottom,"menu must stay inside canvas"); assert(boxes.active.x>=boxes.menu.x&&boxes.active.right<=boxes.menu.right&&boxes.active.y>=boxes.menu.y&&boxes.active.bottom<=boxes.menu.bottom,"focused action must remain visible");
 }
 assert.deepEqual(errors,[]); await page.close();
} finally { await browser?.close(); await server.close(); }
