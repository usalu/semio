import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
import {readLedger,waitLedger} from './ledger-test-utils.mjs';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit}=await import('playwright');
const root=resolve(process.argv[2]??'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try{for(const [family,type] of Object.entries({chromium,webkit})){
 const browser=await type.launch(family==='chromium'?{channel:'chromium',headless:true}:{headless:true});
 for(const [lang,width] of [['en',1280],['de',320]]){
  const context=await browser.newContext({locale:lang,viewport:{width,height:720}}),page=await context.newPage(),errors=[];
  page.on('pageerror',e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.address().port+'/');
  const capture=page.locator('[data-action="reference-capture"]'),clear=page.locator('[data-action="reference-clear"]'),undo=page.locator('[data-action="reference-undo"]'),listen=page.locator('[data-action="audition-reference"]'),dim=page.locator('[data-path="room.width"]');
  const reference=()=>page.evaluate(()=>JSON.parse(localStorage.getItem('semio-acoustic-reference')||'null'));
  await capture.click();assert.equal((await reference()).room.width,10);
  await dim.fill('14');await dim.dispatchEvent('change');await waitLedger(page,r=>r?.revision>=1,'width 14');
  const roomBefore=await readLedger(page);await capture.click();assert.equal((await reference()).room.width,14);
  await undo.focus();await page.keyboard.press('Enter');assert.equal(await capture.evaluate(el=>document.activeElement===el),true,'focus moves to capture after undo');assert.equal((await reference()).room.width,10);assert.deepEqual(await readLedger(page),roomBefore);
  await capture.click();await listen.click();assert.equal(await listen.getAttribute('aria-pressed'),'true');
  await clear.click();assert.equal(await reference(),null);assert.equal(await listen.isDisabled(),true);
  await page.reload();assert.equal(await undo.isEnabled(),true,'undo survives same-tab reload');
  const peer=await context.newPage();await peer.goto(page.url());assert.equal(await peer.locator('[data-action="reference-undo"]').isDisabled(),true,'new tab has no recovery record');
  await undo.click();assert.equal((await reference()).room.width,14);assert.equal(await listen.getAttribute('aria-pressed'),'true');assert.deepEqual(await readLedger(page),roomBefore);
  await dim.fill('12');await dim.dispatchEvent('change');await waitLedger(page,r=>r?.revision>=2,'width 12');
  await page.evaluate(()=>{const original=Storage.prototype.setItem;Storage.prototype.setItem=function(key,value){if(this===sessionStorage&&key==='semio-acoustic-reference-undo')throw new Error('quota');return original.call(this,key,value)}});
  await capture.click();assert.equal((await reference()).room.width,12);await undo.click();assert.equal((await reference()).room.width,14,'memory recovery survives session write failure');
  await capture.click();assert.equal((await reference()).room.width,12);
  await peer.waitForFunction(()=>document.querySelector('[data-path="room.width"]').value==='12',null,{polling:100});
  await peer.locator('[data-path="room.width"]').fill('11');await peer.locator('[data-path="room.width"]').dispatchEvent('change');await waitLedger(peer,r=>r?.revision>=3,'peer width');
  await peer.locator('[data-action="reference-capture"]').click();assert.equal((await reference()).room.width,11);
  await undo.click();assert.equal((await reference()).room.width,11,'undo does not overwrite another tab');
  assert.match(await page.locator('section.analysis-card').filter({has:capture}).innerText(),lang==='en'?/changed in another tab/:/anderen Tab geändert/);
  assert.deepEqual(errors,[]);console.log(JSON.stringify({family,lang,width,passed:true}));await context.close();
 }await browser.close();
}}finally{server.close()}
