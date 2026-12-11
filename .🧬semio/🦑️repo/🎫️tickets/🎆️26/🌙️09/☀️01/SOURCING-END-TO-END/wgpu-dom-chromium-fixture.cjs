const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const ts = require("typescript");
const { chromium } = require("playwright");
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu";
const compile = name => ts.transpileModule(fs.readFileSync(path.join(base, name, "🟦️.ts"), "utf8"), { compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 } }).outputText;
const mirror = compile("♿️accessibility-mirror");
const wire = compile("🎮️input-wire").replace(/^import .*;\s*$/m, "");
const fixture = `
const root = document.querySelector("main"), canvas = document.querySelector("canvas");
window.events = []; window.actions = [];
const projection = [{windowId:"grid",windowGeneration:1,nodes:[
{nodeId:1,key:"grid",role:"application",keyboardGrid:true,depth:0,live:"off",focusable:true,tabbable:true,actionable:true},
{nodeId:2,key:"text",role:"textbox",depth:0,live:"off",focusable:true,tabbable:true,editable:true},
{nodeId:3,key:"increase",role:"button",label:"Increase Curated",depth:0,live:"off",focusable:true,tabbable:true,actionable:true}
]}];
const mirror = createAccessibilityMirror(root,{enqueueLossless:e=>(window.actions.push(e),true),introspect:async()=>JSON.stringify({windows:projection})},"en",canvas);
wireBrowserKeyboard(root,canvas,e=>window.events.push(e));
mirror.refresh();
`;
(async () => {
 const browser = await chromium.launch({headless:true});
 try {
  const page = await browser.newPage();
  const faults=[]; page.on("pageerror", e=>faults.push(e.message));
  await page.setContent('<main><button id="before">Before</button><canvas tabindex="0"></canvas></main>');
  await page.addScriptTag({type:"module",content:mirror+"\n"+wire+"\n"+fixture});
  await page.waitForSelector('[data-node-key="grid"]', {state:'attached'});
  await page.locator("canvas").focus();
  await page.keyboard.press("Tab");
  assert.equal(await page.evaluate(()=>document.activeElement?.dataset.nodeKey),"grid","Tab reaches grid");
  const check = async key => {
   const previous = await page.evaluate(()=>window.events.length);
   await page.keyboard.press(key);
   const observed = await page.evaluate(n=>window.events.slice(n), previous);
   const expected = key === "Space" ? " " : key;
   assert.deepEqual(observed.map(e=>[e.type,e.key]),[["keydown",expected],["keyup",expected]]);
   assert.equal(await page.evaluate(()=>document.activeElement?.dataset.nodeKey),"grid");
  };
  await check("ArrowRight"); await check("Space"); await check("Tab");
  await page.locator('[data-node-key="text"]').focus();
  const before = await page.evaluate(()=>window.events.length);
  await page.keyboard.type("abc");
  assert.equal(await page.locator('[data-node-key="text"]').inputValue(),"abc");
  assert.equal(await page.evaluate(()=>window.events.length),before);
  assert.equal(await page.evaluate(()=>window.actions.filter(e=>e.kind==="accessibility-value").at(-1)?.value),"abc");
  const increase = page.getByRole("button", { name: "Increase Curated", exact: true });
  await assert.rejects(() => increase.click({ timeout: 500 }), error => error.name === "TimeoutError");
  const activated = () => page.evaluate(() => window.actions.filter(e => e.kind === "accessibility-activate" && e.nodeKey === "increase"));
  assert.deepEqual(await activated(), []);
  await increase.press("Enter");
  assert.deepEqual(await activated(), [{kind:"accessibility-activate",windowId:"grid",windowGeneration:1,nodeId:3,nodeKey:"increase"}]);
  assert.deepEqual(faults,[]);
  console.log("PASS Chromium: Tab reaches Grid; ArrowRight, Space and Tab forward keydown/keyup and retain focus; text input remains native and publishes abc; an obscured accessibility button activates exactly once through Enter.");
 } finally { await browser.close(); }
})().catch(error=>{console.error(error);process.exitCode=1});
