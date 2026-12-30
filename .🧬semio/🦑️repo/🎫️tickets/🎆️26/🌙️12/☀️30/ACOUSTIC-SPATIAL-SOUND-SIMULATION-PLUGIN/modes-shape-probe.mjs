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
 const launchers={chromium,webkit,firefox};
 const names=process.env.ACOUSTIC_TEST_BROWSER?[process.env.ACOUSTIC_TEST_BROWSER]:['chromium','webkit'];
 for(const name of names) {
  const type=launchers[name];assert.ok(type);
  const browser=await type.launch(name==='chromium'?{channel:'chromium',headless:true}:{headless:true});
  try { for(const locale of ['en','de']) {
   const context=await browser.newContext({locale,viewport:{width:locale==='en'?1280:320,height:720}}),page=await context.newPage(),errors=[];
   page.on('pageerror', e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.address().port+'/');
   const panel=page.locator('[data-room-modes]'),shape=panel.locator('[data-mode-shape]');await shape.waitFor();
   assert.equal(await shape.evaluate(el=>el.open),false);assert.equal(await shape.locator('[data-shape-grid]').count(),0);
   await shape.locator('summary').focus();await page.keyboard.press('Enter');
   const grid=shape.locator('[data-shape-grid]');await grid.waitFor();assert.equal(await shape.locator('[data-shape-index]').count(),441);
   assert.equal(await shape.locator('[data-shape-height]').inputValue(),'1.5');
   const read=()=>shape.locator('[data-shape-readout]').innerText();
   await grid.focus();await page.keyboard.press('ArrowRight');assert.equal(await grid.evaluate(el=>document.activeElement===el),true);
   assert.match(await read(),/x 5[,.]50 m/);
   await shape.locator('[data-shape-index="0"]').click({force:true});
   assert.match(await read(),/x 0[,.]00 m/);assert.match(await read(),/y 0[,.]00 m/);
   const mode=(await panel.locator('[data-mode-id]:checked').getAttribute('data-mode-id')).split(',').map(Number);
   const expected=Math.cos(Math.PI*mode[2]*1.5/3);
   const actual=Number((await shape.locator('[data-shape-value]').getAttribute('data-value')));
   assert.ok(Math.abs(actual-expected)<1e-10, JSON.stringify({actual,expected,mode}));
   const height=shape.locator('[data-shape-height]');await height.fill('0');await height.dispatchEvent('change');
   assert.equal(Number(await shape.locator('[data-shape-value]').getAttribute('data-value')),1);
   await shape.locator('[data-action="shape-listener"]').click();assert.equal(await height.inputValue(),'1.5');
   await panel.locator('[data-mode-id]').nth(1).check();assert.equal(await shape.evaluate(el=>el.open),true);assert.equal(await shape.locator('[data-shape-index]').count(),441);
   if(name==='chromium' && locale==='en') {
    const before=await readLedger(page), width=page.locator('[data-path="room.width"]');await width.fill('100');await width.dispatchEvent('change');
    await waitLedger(page,record=>record?.revision>(before?.revision??0),'elongated room');
    await page.waitForFunction(()=>!document.querySelector('.topbar [role=status]').textContent.includes('Saving room'));
    const ids=await panel.locator('[data-mode-id]').evaluateAll(nodes=>nodes.map(node=>node.dataset.modeId));
    const largest=ids.map(id=>id.split(',').map(Number)).sort((a,b)=>b[0]-a[0])[0];
    assert.ok(largest[0]>10,JSON.stringify(largest));
    await panel.locator('[data-mode-id="'+largest.join(',')+'"]').check();
    const cols=Math.max(21,2*largest[0]+1),rows=Math.max(21,2*largest[1]+1);
    assert.equal(await shape.locator('[data-shape-index]').count(),cols*rows);
    await shape.locator('[data-shape-index="0"]').click({force:true});
    const actual=Number(await shape.locator('[data-shape-value]').getAttribute('data-value'));
    assert.ok(Math.abs(actual-Math.cos(Math.PI*largest[2]*1.5/3))<1e-10);
   }
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=document.documentElement.clientWidth+1),true);
   assert.deepEqual(errors,[]);console.log(JSON.stringify({browser:name,locale,passed:true}));await context.close();
  }} finally {await browser.close()}
 }
} finally {server.close()}
