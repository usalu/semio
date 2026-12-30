import { createServer } from 'vite';
import { compile } from 'tailwindcss';
import { chromium, firefox, webkit } from 'playwright';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { mkdtemp, readdir, readFile, rm } from 'node:fs/promises';
const utilities=(await compile('@tailwind utilities;')).build(['[&_*]:touch-none','[&_*]:[touch-action:auto!important]']);
const root=process.cwd(),ticket=path.dirname(fileURLToPath(import.meta.url));
const stylesDir=process.env.NOTE_PREVIEW_STYLES_DIR??path.resolve(root,'../note.semio-tech.com/🧶️bundles'), styles=await readdir(stylesDir);
const css=Object.fromEntries(['renderer','host'].map(kind=>{const name=styles.find(x=>x.includes(kind+'-styles-')&&x.endsWith('.css'));if(!name)throw Error('Missing '+kind+' stylesheet');return [kind,path.join(stylesDir,name)]}));
const entry=path.join(ticket,'🧪️text-scroll-browser.html'),relative=path.relative(root,entry).split(path.sep).join('/');
const server=await createServer({configFile:false,root,plugins:[{name:'fixture-styles',configureServer(server){server.middlewares.use(async(req,res,next)=>{const kind=req.url==='/__preview_styles__/renderer.css'?'renderer':req.url==='/__preview_styles__/host.css'?'host':null;if(!kind)return next();try{res.setHeader('content-type','text/css');res.end((await readFile(css[kind],'utf8'))+(kind==='host'?'\n'+utilities:''))}catch(e){next(e)}})}}],cacheDir:path.join(ticket,'🗑️generated','vite-text-scroll'),logLevel:'error',server:{host:'127.0.0.1',port:0,watch:{ignored:'**/*'},fs:{allow:[root]}},optimizeDeps:{entries:[entry]}});
const useWebKit = process.argv.includes("--webkit");
const useFirefox = process.argv.includes("--firefox");
const engine = useFirefox ? firefox : useWebKit ? webkit : chromium;
let browser;
let isolatedHome;
try {
  await server.listen();
  const base = "http://127.0.0.1:" + server.httpServer.address().port + "/" + encodeURI(relative);
  if (useFirefox && process.platform === "darwin") isolatedHome = await mkdtemp(path.join(ticket, "🗑️generated", "viewer-firefox-home-"));
  const launch = isolatedHome ? { env: { ...process.env, CFFIXED_USER_HOME: isolatedHome } } : engine === chromium ? { args: ["--disable-dev-shm-usage"] } : {};
  browser = await engine.launch(launch);
if (process.argv.includes("--keyboard-chain")) {
  const context = await browser.newContext({ viewport: { width: 800, height: 600 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", error => errors.push(String(error)));
  await page.goto(base + "?mode=nested", { waitUntil: "networkidle", timeout: 45000 });
  const canvas = page.locator("[data-surface-id]");
  const first = page.getByRole("group", { name: "Long text" });
  const link = page.getByRole("link", { name: "Final link" });
  const far = page.getByRole("group", { name: "Far text" });
  await first.waitFor();
  assert.equal(await far.count(), 0);
  await canvas.focus();
  await page.keyboard.press("Tab");
  assert(await first.evaluate(e => document.activeElement === e));
  if (useWebKit) await link.focus();
  else await page.keyboard.press("Tab");
  assert(await link.evaluate(e => document.activeElement === e));
  await page.keyboard.press("Shift+Tab");
  assert(await first.evaluate(e => document.activeElement === e));
  if (useWebKit) await link.focus();
  else await page.keyboard.press("Tab");
  assert(await link.evaluate(e => document.activeElement === e));
  await page.keyboard.press("Tab");
  await far.waitFor();
  await page.waitForFunction(() => document.activeElement?.getAttribute("data-ink-block-id") === "far-text");
  const actions = await page.evaluate(() => globalThis.fixtureActions);
  assert.deepEqual(actions, []);
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ mode: "viewer-nested-tab", engine: engine.name(), focused: await far.getAttribute("data-ink-block-id"), actions, errors }));
  await context.close();
} else {
const context=await browser.newContext({viewport:{width:800,height:600}}),page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(String(e)));await context.route('https://example.test/**',r=>r.fulfill({status:200,body:'activated'}));await page.goto(base+'?mode=widget',{waitUntil:'networkidle',timeout:45000});await page.waitForTimeout(1000);const link=page.getByRole('link',{name:'Widget link'});await link.waitFor();const detail=await link.evaluate(e=>({link:getComputedStyle(e).pointerEvents,decoration:getComputedStyle(e.closest('[data-ink-layer]')).pointerEvents}));assert.deepEqual(detail,{link:'auto',decoration:'none'});const world=page.locator('[data-ink-world]'),before=await world.evaluate(e=>getComputedStyle(e).transform);await page.evaluate(()=>globalThis.fixtureActions.length=0);const pending=context.waitForEvent('page',{timeout:5000});await link.click();const popup=await pending;await popup.waitForLoadState();assert.equal(popup.url(),'https://example.test/');const after=await world.evaluate(e=>getComputedStyle(e).transform),actions=await page.evaluate(()=>globalThis.fixtureActions);assert.equal(after,before);assert.deepEqual(actions,[]);assert.deepEqual(errors,[]);console.log(JSON.stringify({mode:'readonly-widget-stack',detail,opened:popup.url(),cameraBefore:before,cameraAfter:after,actions,errors}));await context.close();
}
} finally {
  await browser?.close();
  await server.close();
  if (isolatedHome) {
    execFileSync("/bin/chmod", ["-R", "-P", "-N", isolatedHome]);
    await rm(isolatedHome, { recursive: true, force: true });
  }
}
