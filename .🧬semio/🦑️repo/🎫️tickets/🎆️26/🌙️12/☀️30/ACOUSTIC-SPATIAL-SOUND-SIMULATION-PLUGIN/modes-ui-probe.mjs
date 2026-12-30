import {readLedger,waitLedger} from "./ledger-test-utils.mjs";
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit,firefox}=await import('playwright');
const root=resolve(process.argv[2]||'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.json':'application/json','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try {
 const name=process.env.ACOUSTIC_TEST_BROWSER??'chromium';
 const type={chromium,webkit,firefox}[name];assert.ok(type);
 const browser=await type.launch(name==='chromium'?{channel:'chromium',headless:true}:{headless:true});
 try {
  for(const locale of ['en','de']) for(const width of [320,1280]) {
   const context=await browser.newContext({locale,viewport:{width,height:720}}),page=await context.newPage(),errors=[];
   page.on('pageerror', e=>errors.push(e.message));
   await page.goto('http://127.0.0.1:'+server.address().port+'/');
   const panel=page.locator('[data-room-modes]');await panel.waitFor();
   const rows=panel.locator('[data-mode-id]');assert.ok(await rows.count()>0);
   assert.equal(await panel.locator('[data-mode-ceiling]').inputValue(),'200');
   await rows.nth(1).evaluate(el=>el.dataset.testIdentity='retained');
   await rows.first().focus();await page.keyboard.press('ArrowDown');
   assert.equal(await rows.nth(1).isChecked(),true);
   assert.equal(await rows.nth(1).getAttribute('data-test-identity'),'retained');
   assert.equal(await rows.nth(1).evaluate(el=>document.activeElement===el),true);
   await panel.locator('[data-mode-ceiling]').fill('50');await panel.locator('[data-mode-ceiling]').dispatchEvent('change');
   for(const hz of await panel.locator('[data-mode-frequency]').allTextContents()) assert.ok(Number(hz.replace(',','.'))<=50.05);
   await panel.locator('[data-mode-ceiling]').fill('500');await panel.locator('[data-mode-ceiling]').dispatchEvent('change');
   assert.equal(await panel.locator('[data-mode-id]').count(),64);
   assert.match(await panel.innerText(), locale === 'en' ? /first 64/ : /ersten 64/);
   if(locale==='en' && width===1280) {
    await panel.locator('[data-mode-id]').first().focus();
    for(let i=0;i<25;i++) await page.keyboard.press('ArrowDown');
    const selected=panel.locator('[data-mode-id]:checked');
    assert.equal(await selected.evaluate(el=>document.activeElement===el),true);
    assert.ok(await panel.locator('.modes-table').evaluate(el=>el.scrollTop)>0);
    assert.equal(await selected.evaluate(el=>{const a=el.getBoundingClientRect(),b=el.closest('.modes-table').getBoundingClientRect();return a.top>=b.top&&a.bottom<=b.bottom}),true);
    for (const axis of ['width','depth','height']) {
     const before=await readLedger(page);
     const input=page.locator('[data-path="room.'+axis+'"]');await input.fill('6');await input.dispatchEvent('change');
     await waitLedger(page, record=>record?.revision>(before?.revision ?? 0),'room dimension');
    }
    const tied=['0,0,1','0,1,0','1,0,0'];
    const frequency=[];
    for(const id of tied){const radio=panel.locator('[data-mode-id="'+id+'"]');await radio.check();frequency.push(await radio.locator('xpath=../..').locator('[data-mode-frequency]').innerText());assert.match(await panel.locator('[aria-live="polite"]').innerText(),new RegExp('\\('+id.replaceAll(',',', ')))}
    assert.equal(new Set(frequency).size,1,'tied frequencies stay separately selectable');
   }
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth <= document.documentElement.clientWidth+1),true);
   assert.deepEqual(errors,[]);console.log(JSON.stringify({locale,width,passed:true}));await context.close();
  }
 } finally {await browser.close()}
} finally {server.close()}
