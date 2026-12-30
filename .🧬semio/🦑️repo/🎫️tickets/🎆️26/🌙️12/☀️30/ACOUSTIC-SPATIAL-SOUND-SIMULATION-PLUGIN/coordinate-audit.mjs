import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
import {waitLedger} from './ledger-test-utils.mjs';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit}=await import('playwright');
const root=resolve(process.argv[2]??'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try{for(const [family,type] of Object.entries({chromium,webkit})){
 const browser=await type.launch(family==='chromium'?{channel:'chromium',headless:true}:{headless:true});
 for(const [locale,width] of [['en',1280],['de',320]]){
  const context=await browser.newContext({locale,viewport:{width,height:720}}),page=await context.newPage(),errors=[];
  page.on('pageerror',error=>errors.push(error.message));await page.goto('http://127.0.0.1:'+server.address().port+'/');
  const source=locale==='en'?'Sound source':'Schallquelle',listener=locale==='en'?'Listener':'Hörposition';
  const sx=page.locator('[data-path="source.position.x"]'),rx=page.locator('[data-path="receiver.position.x"]');await sx.waitFor();
  const names=async(srcIndex,listenerIndex)=>{
   for(const axis of ['X','Y','Z']){
    assert.equal(await page.getByRole('spinbutton',{name:source+' '+srcIndex+', '+axis+' · m',exact:true}).count(),1);
    assert.equal(await page.getByRole('spinbutton',{name:listener+' '+listenerIndex+', '+axis+' · m',exact:true}).count(),1);
   }
   assert.equal(await page.getByRole('region',{name:source,exact:true}).count(),1);
   assert.equal(await page.getByRole('region',{name:listener,exact:true}).count(),1);
  };
  await names(1,1);
  const oldReceiver=await rx.inputValue();await sx.focus();await page.keyboard.press('ArrowUp');
  await waitLedger(page,r=>r?.revision>=1,'source keyboard edit');
  assert.equal(Number(await sx.inputValue()),2.1);assert.equal(await rx.inputValue(),oldReceiver);
  assert.equal(await sx.evaluate(el=>document.activeElement===el),true);
  await page.locator('[data-action="add-source"]').click();await waitLedger(page,r=>r?.revision>=2,'add source');await names(2,1);
  await page.locator('[data-select="source"]').selectOption('0');await names(1,1);
  await page.locator('[data-select="source"]').selectOption('1');await names(2,1);
  await page.locator('[data-action="add-receiver"]').click();await waitLedger(page,r=>r?.revision>=3,'add listener');await names(2,2);
  const originalSource=await sx.inputValue();await rx.focus();await page.keyboard.press('ArrowUp');
  await waitLedger(page,r=>r?.revision>=4,'listener keyboard edit');
  assert.equal(Number(await rx.inputValue()),6.1);assert.equal(await sx.inputValue(),originalSource);
  assert.equal(await rx.evaluate(el=>document.activeElement===el),true);
  assert.deepEqual(errors,[]);console.log(JSON.stringify({family,locale,width,passed:true}));await context.close();
 }await browser.close();
}}finally{server.close()}
