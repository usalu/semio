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
const server=await createServer({configFile:false,root,plugins:[{name:"fixture-styles",configureServer(server){server.middlewares.use(async(req,res,next)=>{const kind=req.url==="/__preview_styles__/renderer.css"?"renderer":req.url==="/__preview_styles__/host.css"?"host":null;if(!kind)return next();try{res.setHeader("content-type","text/css");res.end(await readFile(css[kind]));}catch(e){next(e)}})}}],cacheDir:path.join(ticket,"🗑️generated","vite-chooser"),logLevel:"error",server:{host:"127.0.0.1",port:0,strictPort:false,watch:{ignored:"**/*"},fs:{allow:[root]}},optimizeDeps:{entries:[html]}});
let browser;try {
 await server.listen(); browser=await chromium.launch({headless:true,args:["--disable-dev-shm-usage"]});
 const page=await browser.newPage({viewport:{width:800,height:600},locale:"en-US"}),errors=[]; page.on("pageerror",e=>errors.push(String(e)));
 await page.goto("http://127.0.0.1:"+server.httpServer.address().port+"/"+encodeURI(relative),{waitUntil:"networkidle",timeout:45000});
 const insert=page.locator("[data-ink-insert-button]"); await insert.waitFor(); await insert.focus(); await page.keyboard.press("Enter"); await page.keyboard.press("End");
 assert.equal(await page.evaluate(()=>document.activeElement?.textContent?.trim()),"Choose files");
 const pending=page.waitForEvent("filechooser",{timeout:10000}); await page.keyboard.press("Enter"); const chooser=await pending; assert.equal(chooser.isMultiple(),true);
 await chooser.setFiles([{name:"first.bin",mimeType:"application/octet-stream",buffer:Buffer.from([1,2,3,4])},{name:"second.txt",mimeType:"text/plain",buffer:Buffer.from("hello chooser")}]);
 await page.waitForFunction(()=>globalThis.chooserActions.filter(a=>a.action==="inkApplyEvents").length===2,undefined,{timeout:10000});
 const events=await page.evaluate(()=>globalThis.chooserActions.filter(a=>a.action==="inkApplyEvents").flatMap(a=>JSON.parse(a.args.eventsJson)));
 assert.equal(events.length,2); assert(events.every(e=>e.operation==="importContent")); assert.deepEqual(events.map(e=>e.items[0].name),["first.bin","second.txt"]); assert.equal(events[0].items[0].dataUrl,"data:application/octet-stream;base64,AQIDBA=="); assert.equal(events[1].items[0].text,"hello chooser"); assert.equal(events[1].x-events[0].x,24); assert.equal(events[1].y-events[0].y,24); assert.deepEqual(errors,[]);
 console.log(JSON.stringify({chooserMultiple:true,events,errors})); await page.close();
} finally { await browser?.close(); await server.close(); }
