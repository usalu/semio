import {readLedger,waitLedger} from "./ledger-test-utils.mjs";
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
import {csvParse} from 'd3-dsv';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit,firefox}=await import('playwright');
const root=resolve(process.argv[2]||'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.json':'application/json','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try {
 const browsers={chromium,webkit,firefox};
 const candidates=process.env.ACOUSTIC_TEST_BROWSER?[process.env.ACOUSTIC_TEST_BROWSER]:['chromium','webkit'];
 for(const name of candidates) {
  const type=browsers[name];
  assert.ok(type, 'Unknown browser '+name);
  const browser=await type.launch(name==='chromium'?{channel:'chromium',headless:true}:{headless:true});
  try {for(const locale of ['en','de']) {
   const context=await browser.newContext({locale,viewport:{width:locale==='en'?1280:320,height:720}}),page=await context.newPage(),errors=[];
   page.setDefaultTimeout(3000);page.on('pageerror', e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.address().port+'/');
   const panel=page.locator('[data-spectrum-panel]');await panel.waitFor();
   assert.equal(await panel.locator('[data-spectrum-inspect]').count(),0);
   assert.equal(await panel.locator('[data-action="spectrum-csv"]').count(),0);
   await panel.locator('[data-action="spectrum-start"]').click();
   await panel.locator('[data-spectrum-inspect]').waitFor({timeout:30000});
   const slider=panel.locator('[data-spectrum-inspect]');const initial=Number(await slider.inputValue());
   await slider.focus();await page.keyboard.press('ArrowRight');assert.equal(Number(await slider.inputValue()),initial+1);assert.equal(await slider.evaluate(el=>document.activeElement===el),true);
   assert.ok(await panel.locator('[data-spectrum-row]').count()>10);
   const downloadPromise=page.waitForEvent('download');await panel.locator('[data-action="spectrum-csv"]').click();
   const file=await downloadPromise;assert.equal(file.suggestedFilename(),'semio-acoustic-headphone-response.csv');
   const rows=csvParse(await readFile(await file.path(),'utf8'));
   assert.deepEqual(rows.columns,['frequency_hz','left_db_re_unity','right_db_re_unity','sample_rate_hz','fft_resolution_hz']);
   assert.equal(rows.length,55);assert.ok(rows.some(row=>row.left_db_re_unity!==''&&Number.isFinite(Number(row.left_db_re_unity))));
   assert.ok(rows.every(row=>Number(row.sample_rate_hz)===48000&&Math.abs(Number(row.fft_resolution_hz)-48000/65536)<1e-10));
   assert.ok((await panel.locator('[data-spectrum-value]').innerText()).includes('Hz'));
   await page.locator('[data-select="monitor"]').selectOption('1000');assert.equal(await panel.locator('[data-spectrum-inspect]').count(),1);
   await page.locator('[data-select="mode"]').selectOption('direct');assert.equal(await panel.locator('[data-spectrum-inspect]').count(),1);
   const before=await readLedger(page),width=page.locator('[data-path="room.width"]');await width.fill('9');await width.dispatchEvent('change');
   await waitLedger(page,record=>record?.revision>(before?.revision??0),'room edit');
   await page.waitForFunction(()=>!document.querySelector('[data-spectrum-inspect]'));
   assert.equal(await panel.locator('[data-action="spectrum-csv"]').count(),0);
   await page.evaluate(()=>{document.querySelector('[data-action="spectrum-start"]').click();document.querySelector('[data-action="spectrum-cancel"]').click()});
   assert.equal(await panel.locator('[data-spectrum-inspect]').count(),0);
   if(name==='chromium' && locale==='en') {
    await page.locator('[data-action="reference-capture"]').click();
    await page.locator('[data-action="audition-reference"]').click();
    await panel.locator('[data-action="spectrum-start"]').click();
    await panel.locator('[data-spectrum-inspect]').waitFor({timeout:30000});
    assert.match(await panel.locator('[data-spectrum-context]').innerText(),/Reference/);
    await page.locator('[data-action="audition-current"]').click();
    assert.equal(await panel.locator('[data-spectrum-inspect]').count(),0);
    await page.locator('[data-select="audioScope"]').selectOption('all');
    await page.locator('[data-mix-key="muted-0"]').click();
    assert.equal(await panel.locator('[data-action="spectrum-start"]').isDisabled(),true);
    assert.match(await panel.innerText(),/Select at least one source/);
   }
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=document.documentElement.clientWidth+1),true);
   assert.deepEqual(errors,[]);console.log(JSON.stringify({browser:name,locale,passed:true}));await context.close();
  }} finally {await browser.close()}
 }
} finally {server.close()}
