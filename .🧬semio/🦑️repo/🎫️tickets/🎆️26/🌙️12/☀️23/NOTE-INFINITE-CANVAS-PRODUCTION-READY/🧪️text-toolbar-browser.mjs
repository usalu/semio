import { createServer } from "vite";
import { chromium } from "playwright";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import path from "node:path";
import { readdir, readFile, realpath } from "node:fs/promises";
const root = process.cwd();
const ticket = path.dirname(fileURLToPath(import.meta.url));
const videoData=(await readFile(path.join(root,"🧰️framework/🔨️modules/🖼️assets/🪧️logos/🎞️animation/🎬️animation.mp4"))).toString("base64");
const stylesDir = process.env.NOTE_PREVIEW_STYLES_DIR ?? path.resolve(root,"../note.semio-tech.com/🧶️bundles");
const styles = await readdir(stylesDir);
const css = Object.fromEntries(["renderer","host"].map(kind=>{ const name=styles.find(value=>value.includes(kind+"-styles-") && value.endsWith(".css")); if(!name) throw Error(`Missing ${kind} stylesheet in ${stylesDir}`); return [kind,path.join(stylesDir,name)]; }));
const relative = path.relative(root, path.join(ticket,"🧪️text-toolbar-browser.html")).split(path.sep).join("/");
const fonts=await realpath(path.join(root,'node_modules/katex/dist/fonts'));
const server = await createServer({ configFile: false, root, plugins:[{name:'fixture-fonts',configureServer(server){server.middlewares.use(async(req,res,next)=>{const pathname=decodeURIComponent(new URL(req.url,'http://localhost').pathname);if(!pathname.startsWith('/🖼️assets/🔤️fonts/')||!pathname.endsWith('.woff2'))return next();const base=path.resolve(root,'../note.semio-tech.com/🖼️assets/🔤️fonts'),file=path.resolve(base,'.'+pathname.slice('/🖼️assets/🔤️fonts'.length));if(!file.startsWith(base+path.sep))return next();try{res.setHeader('content-type','font/woff2');res.end(await readFile(file))}catch(error){next(error)}})}},{name:"fixture-styles",configureServer(server){server.middlewares.use(async (req,res,next)=>{const kind = req.url === "/__preview_styles__/renderer.css" ? "renderer" : req.url === "/__preview_styles__/host.css" ? "host" : null; if(!kind)return next(); try { res.setHeader("content-type","text/css");res.end(await readFile(css[kind])); } catch(error) { next(error); }});}}], cacheDir:path.join(ticket,"🗑️generated","vite-text-toolbar"), logLevel:"error", server:{ host:"127.0.0.1", port:0, strictPort:false, watch:{ignored:"**/*"}, fs:{allow:[root,fonts]} }, optimizeDeps:{entries:[path.join(ticket,"🧪️text-toolbar-browser.html")] } });
let browser;try{await server.listen();const base="http://127.0.0.1:"+server.httpServer.address().port+"/"+encodeURI(relative);browser=await chromium.launch({headless:true,args:["--disable-dev-shm-usage"]});const context=await browser.newContext({viewport:{width:320,height:480},hasTouch:true,isMobile:true,locale:"en-US"}),page=await context.newPage(),errors=[];page.on("pageerror",e=>{errors.push(String(e));console.log("PAGEERROR",String(e))});await page.goto(base,{waitUntil:"networkidle",timeout:45000});const editor=page.getByRole("textbox"),group=page.getByRole("group").first(),buttons=group.locator("button");await editor.waitFor({timeout:3000});await page.waitForTimeout(100);assert.equal(await buttons.count(),12);const outer=await group.boundingBox();assert(outer&&outer.x>=0&&outer.y>=0&&outer.x+outer.width<=320&&outer.y+outer.height<=480,JSON.stringify(outer));const boxes=await buttons.evaluateAll(els=>els.map(e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height}}));assert(boxes.every(b=>b.width>=44&&b.height>=44&&b.x>=0&&b.y>=0&&b.x+b.width<=320&&b.y+b.height<=480),JSON.stringify(boxes));await editor.evaluate(e=>{const r=document.createRange(),s=window.getSelection();r.selectNodeContents(e);s.removeAllRanges();s.addRange(r)});await editor.press("F10");assert.equal(await page.evaluate(()=>document.activeElement?.getAttribute("aria-label")),"Bold");await page.keyboard.press("Tab");assert.equal(await page.evaluate(()=>document.activeElement?.getAttribute("aria-label")),"Italic");await page.keyboard.press("Escape");assert(await editor.evaluate(e=>document.activeElement===e));assert.equal(await page.evaluate(()=>window.getSelection()?.toString()),"example");await editor.press("F10");for(let i=0;i<11;i++)await page.keyboard.press("Tab");assert.equal(await page.evaluate(()=>document.activeElement?.getAttribute("aria-label")),"Link");await page.keyboard.press("Enter");const keyboardUrl=page.getByRole("textbox",{name:/link url/i});await keyboardUrl.waitFor();await keyboardUrl.fill("https://example.test/");await keyboardUrl.press("Enter");assert.equal(await editor.locator("a").getAttribute("href"),"https://example.test/");await editor.evaluate(e=>{const r=document.createRange(),s=window.getSelection();r.selectNodeContents(e);s.removeAllRanges();s.addRange(r)});await page.getByRole("button",{name:"Link",exact:true}).tap();const url=page.getByRole("textbox",{name:/link url/i});await url.waitFor();await url.fill("https://example.test/");await url.press("Enter");assert.equal(await editor.locator("a").getAttribute("href"),"https://example.test/");assert.equal(await editor.textContent(),"example");assert.deepEqual(await page.evaluate(()=>globalThis.commits),[]);assert.deepEqual(errors,[]);console.log(JSON.stringify({outer,buttons:boxes.length,minWidth:Math.min(...boxes.map(b=>b.width)),minHeight:Math.min(...boxes.map(b=>b.height)),linkPanel:true,commit:false,coarse:true}));await context.close();

const localized = await browser.newContext({ viewport: { width: 320, height: 480 }, hasTouch: true, isMobile: true, locale: "de-DE" });
const german = await localized.newPage();
await german.goto(base + "?locale=de", { waitUntil: "networkidle", timeout: 45000 });
const germanEditor = german.getByRole("textbox", { name: "Blocktext" });
await germanEditor.waitFor();
await germanEditor.locator("a").evaluate((anchor) => document.getSelection().collapse(anchor.firstChild, 1));
await german.getByRole("button", { name: "Link", exact: true }).tap();
const panel = german.getByRole("group", { name: "Link", exact: true });
await panel.waitFor();
const controls = panel.locator("input,button");
assert.equal(await controls.count(), 4);
const reach = await panel.evaluate((element) => {
  const panel = element.getBoundingClientRect();
  return [...element.querySelectorAll("input,button")].map((control) => {
    const bounds = control.getBoundingClientRect();
    return { label: control.getAttribute("aria-label") ?? control.textContent, width: bounds.width, height: bounds.height, inside: bounds.left >= panel.left && bounds.right <= panel.right };
  });
});
assert(reach.every(({ width, height, inside }) => inside && width >= 44 && height >= 44), JSON.stringify(reach));
await panel.getByRole("button", { name: "Link entfernen" }).tap();
assert.equal(await germanEditor.locator("a").count(), 0);
assert.deepEqual(await german.evaluate(() => globalThis.commits), []);
console.log(JSON.stringify({ language: "de", rootFont: 12, controls: reach }));
await localized.close();
}finally{await browser?.close();await server.close()}
