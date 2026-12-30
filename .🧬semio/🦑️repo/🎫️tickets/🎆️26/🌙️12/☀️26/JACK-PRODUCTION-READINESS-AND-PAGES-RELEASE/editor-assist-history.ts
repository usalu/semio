import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { extname, join } from "node:path";
import { chromium } from "playwright";
const root=process.argv[2]??"/Users/ueli/Documents/jack.semio-tech.com",expectedSite=process.argv[3]??(process.argv[2]?null:"def6d86627a18de9"),fixture=JSON.parse(await readFile(join(import.meta.dirname,"editor-assist-history.json"),"utf8"));
const hosted = process.argv[4] === "--hosted" ? "https://jack.semio-tech.com/" : undefined;
assert.ok(expectedSite,"provide the expected site ID with a candidate root");
const manifest=JSON.parse(await readFile(join(root,"semio-site.json"),"utf8"));assert.equal(manifest.site,expectedSite);
const entries=new Map<string,{sha256:string}>(manifest.files.map((row:{path:string,sha256:string})=>[row.path,row]));
const types:Record<string,string>={".css":"text/css",".html":"text/html",".js":"text/javascript",".json":"application/json",".wasm":"application/wasm",".svg":"image/svg+xml"};
const server=hosted ? undefined : Bun.serve({hostname:"127.0.0.1",port:0,async fetch(request){let path=decodeURIComponent(new URL(request.url).pathname).slice(1);if(!path||path.endsWith('/'))path+='index.html';if(!entries.has(path))return new Response(null,{status:404});let bytes=await readFile(join(root,path));if(createHash('sha256').update(bytes).digest('hex')!==entries.get(path)!.sha256)throw Error('site asset digest mismatch');return new Response(bytes,{headers:{'content-type':types[extname(path)]??'application/octet-stream'}})}});
try{
 const browser=await chromium.launch();try{
  const context=await browser.newContext({locale:'en-US',viewport:fixture.viewport});await context.addInitScript(()=>Object.defineProperty(Navigator.prototype,'gpu',{configurable:true,get:()=>undefined}));
  const page=await context.newPage(),errors:string[]=[];page.on('pageerror',error=>errors.push(error.message));
  if (hosted) {
   const response = await context.request.get(new URL("semio-site.json", hosted).href, {timeout: 15000});
   assert.equal(response.status(), 200);
   assert.deepEqual(await response.json(), manifest);
  }
  await page.goto(hosted ?? server!.url.href,{waitUntil:'domcontentloaded'});
  const editor=page.locator('[data-slot="window"][id="trinity-jack-editor"]'),query=editor.getByRole('textbox',{name:'Jack query'});
  await query.waitFor({timeout:60000});await query.fill(fixture.source);await query.press('End');await query.press('Control+Space');
  const completion=editor.getByRole('listbox').getByRole('option',{name:new RegExp(fixture.completion)}).first();await completion.click();
  const completed=await query.inputValue();assert.ok(completed.includes(fixture.completion));
  await query.focus();await query.press(process.platform==='darwin'?'Meta+z':'Control+z');
  const input = await query.elementHandle();assert(input);
  await page.waitForFunction(([node, value]) => (node as HTMLTextAreaElement).value === value, [input, fixture.source], {timeout: 5000});
  const undone=await query.inputValue();assert.equal(undone,fixture.source,'one Undo must revert completion');
  await query.press(process.platform==='darwin'?'Meta+Shift+z':'Control+Shift+z');
  await page.waitForFunction(([node, value]) => (node as HTMLTextAreaElement).value === value, [input, completed], {timeout: 5000});
  const redone=await query.inputValue();assert.equal(redone,completed,'one Redo must restore completion');
  console.log(JSON.stringify({site:manifest.site,before:fixture.source,completed,afterUndo:undone,afterRedo:redone,focused:await query.evaluate(node=>node===document.activeElement)}));assert.deepEqual(errors,[]);
  await context.close();
 }finally{await browser.close()}
}finally{server?.stop(true)}
