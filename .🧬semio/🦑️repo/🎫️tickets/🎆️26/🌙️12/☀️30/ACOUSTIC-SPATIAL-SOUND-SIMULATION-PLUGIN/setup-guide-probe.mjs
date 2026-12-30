import {readLedger,waitLedger} from "./ledger-test-utils.mjs";
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit}=await import('playwright');
const root=resolve(process.argv[2]||'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.json':'application/json','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try{for(const [name,type] of Object.entries({chromium,webkit})){
 const browser=await type.launch(name==='chromium'?{channel:'chromium',headless:true}:{headless:true});
 for(const lang of ['en','de'])for(const width of [320,1280]){
  const context=await browser.newContext({locale:lang,viewport:{width,height:720}}),page=await context.newPage(),errors=[];
  page.on('pageerror',e=>errors.push(e.message));
  await page.goto('http://127.0.0.1:'+server.address().port+'/');
  const guide=page.locator('[data-fold="setup-guide"]');await guide.waitFor();
  assert.equal(await guide.evaluate(el=>el.open),false,'guide starts closed');
  const before=await readLedger(page);
  await guide.locator('summary').focus();await page.keyboard.press('Enter');assert.equal(await guide.evaluate(el=>el.open),true);
  const steps=[['dimensions','[data-path="room.width"]','dimensions'],['surfaces','[data-select="surface"]','surfaces'],['source','[data-path="source.position.x"]'],['listener','[data-path="receiver.position.x"]'],['listen','[data-action="play"]']];
  for(const [step,selector,section] of steps){
    if(section)await page.locator('[data-fold="'+section+'"]').evaluate(el=>el.open=false);
    await page.locator('[data-action="guide-step"][data-step="'+step+'"]').focus();await page.keyboard.press('Enter');
    assert.equal(await page.locator(selector).evaluate(el=>document.activeElement===el),true,step+' focused');
    if(section)assert.equal(await page.locator('[data-fold="'+section+'"]').evaluate(el=>el.open),true,step+' opened');
    const visible=await page.locator(selector).evaluate(el=>{const r=el.getBoundingClientRect();return r.top>=-1&&r.bottom<=innerHeight+1&&r.left>=-1&&r.right<=innerWidth+1});
    assert.equal(visible,true,step+' visible');
    const outline=await page.locator(selector).evaluate(el=>{const style=getComputedStyle(el);return style.outlineStyle!=='none'&&parseFloat(style.outlineWidth)>0});
    assert.equal(outline,true,step+' focus outline');
  }
  assert.deepEqual(await readLedger(page),before,'navigation does not edit room');
  assert.equal(await guide.evaluate(el=>el.open),true);
  await page.locator('[data-action="guide-step"][data-step="dimensions"]').focus();await page.keyboard.press('Enter');
  await page.locator('[data-path="room.width"]').fill('11');await page.locator('[data-path="room.width"]').dispatchEvent('change');
  await waitLedger(page,record=>record?.revision>0,'room revision');
  assert.equal(await guide.evaluate(el=>el.open),true,'guide stays open after room edit');
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({browser:name,lang,width,result:'pass'}));await context.close();
 }
 await browser.close();
}}finally{server.close()}
