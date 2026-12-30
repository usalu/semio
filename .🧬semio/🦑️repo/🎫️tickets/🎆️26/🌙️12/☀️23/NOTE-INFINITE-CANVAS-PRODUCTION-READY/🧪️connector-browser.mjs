import { createServer } from 'vite';
import { chromium } from 'playwright';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root=process.cwd(),ticket=path.dirname(fileURLToPath(import.meta.url)),entry=path.join(ticket,'🧪️connector-browser.html');
const server=await createServer({configFile:false,root,cacheDir:path.join(ticket,'🗑️generated','vite-connector'),logLevel:'error',server:{host:'127.0.0.1',port:0,watch:{ignored:'**/*'},fs:{allow:[root]}},optimizeDeps:{entries:[entry]}});
let browser;try{await server.listen();const base='http://127.0.0.1:'+server.httpServer.address().port+'/'+encodeURI(path.relative(root,entry).split(path.sep).join('/'));browser=await chromium.launch({headless:true,args:['--disable-dev-shm-usage']});
async function open(mode){const context=await browser.newContext({viewport:{width:800,height:600}}),page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(String(e)));await page.goto(base+'?mode='+mode,{waitUntil:'networkidle',timeout:45000});await page.locator('[data-ink-link]').waitFor();return {context,page,errors}}
{
 const {context,page,errors}=await open('editor');const line=page.locator('[data-ink-link]');await line.focus();await page.keyboard.press('F2');const start=page.getByRole('group',{name:'Connector start'}),end=page.getByRole('group',{name:'Connector end'});assert(await start.evaluate(e=>document.activeElement===e),'F2 focus');await page.keyboard.press('Tab');assert(await end.evaluate(e=>document.activeElement===e),'native Tab');await page.keyboard.press('Escape');assert(await line.evaluate(e=>document.activeElement===e),'Escape return');await page.keyboard.press('F2');await page.keyboard.press('ArrowRight');const actions=await page.evaluate(()=>globalThis.connectorActions.filter(a=>a.action==='inkApplyEvents'));assert.equal(actions.length,1,JSON.stringify(actions));const events=JSON.parse(actions[0].args.eventsJson);assert.equal(events.length,1);const state=JSON.parse(events[0].block.state);assert.deepEqual(state.from,{x:46,y:110});assert.deepEqual(state.to,{x:140,y:135});assert.deepEqual(errors,[]);console.log(JSON.stringify({case:'editor',tab:'start→end',escape:'connector',events:events.length,from:state.from}));await context.close();
}
{
 const {context,page,errors}=await open('attach');await page.locator('[data-ink-link]').focus();await page.keyboard.press('F2');await page.keyboard.press('Space');const actions=await page.evaluate(()=>globalThis.connectorActions.filter(a=>a.action==='inkApplyEvents'));assert.equal(actions.length,1);const events=JSON.parse(actions[0].args.eventsJson),state=JSON.parse(events[0].block.state);assert.deepEqual(state.from,{blockId:'keyboard-anchor',anchor:'w'});assert.deepEqual(errors,[]);console.log(JSON.stringify({case:'attach',events:events.length,from:state.from}));await context.close();
}
{
 const {context,page,errors}=await open('readonly');assert.equal(await page.locator('[data-ink-connector-end]').count(),0);assert.deepEqual(errors,[]);console.log(JSON.stringify({case:'readonly',controls:0}));await context.close();
}
}finally{await browser?.close();await server.close()}
