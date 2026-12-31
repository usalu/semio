import {readLedger,waitLedger} from "./ledger-test-utils.mjs";
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
import {csvParse} from 'd3-dsv';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit}=await import('playwright');
const root=resolve(process.argv[2]??'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try{for(const [name,type] of Object.entries({chromium,webkit})){
 const browser=await type.launch(name==='chromium'?{channel:'chromium',headless:true}:{headless:true});
 for(const lang of ['en','de'])for(const width of [320,1280]){
  const context=await browser.newContext({locale:lang,viewport:{width,height:720}}),page=await context.newPage(),errors=[];
  page.on('pageerror',e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.address().port+'/');
  const order=page.locator('[data-specular-order]'),start=page.locator('[data-action="specular-start"]'),cancel=page.locator('[data-action="specular-cancel"]'),output=page.locator('#specular-result');
  assert.equal(await order.inputValue(),'24');assert.equal(await start.isEnabled(),true);assert.equal(await cancel.isDisabled(),true);
  await order.fill('2');await order.dispatchEvent('change');await start.focus();await page.keyboard.press('Enter');
  await output.locator('tbody tr').first().waitFor({timeout:30000});assert.equal(await output.locator('tbody tr').count(),7);
  assert.match(await output.innerText(),/C50/);assert.match(await output.innerText(),/Ts/);
  const [download]=await Promise.all([page.waitForEvent('download'),page.locator('[data-action="specular-csv"]').click()]);
  assert.equal(download.suggestedFilename(),'semio-acoustic-specular.csv');
  const csv=csvParse(Buffer.concat(await (await download.createReadStream()).toArray()).toString('utf8'));
  assert.equal(csv.length,7);assert.equal(csv[0].model,'specular');assert.equal(csv[0]['frequency (Hz)'],'');assert.equal(csv[0].band,'broadband');assert.ok(csv.slice(1).every(row=>row.band==='octave'));assert.equal(csv[1]['frequency (Hz)'],'125');assert.ok('Ts (ms)' in csv[0]);

  const heading = page.locator('[data-path="receiver.heading"]');
  await heading.fill('90');
  await heading.dispatchEvent('change');
  await waitLedger(page,record=>record?.events.at(-1)?.event?.change?.type==='setReceiverHeading','listener heading');
  assert.equal(await output.locator('tbody tr').count(), 7, 'listener orientation preserves specular metrics');
  await page.locator('[data-action="view-3d"]').click();assert.equal(await output.locator('tbody tr').count(),7,'view change retains results');
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=document.documentElement.clientWidth+1),true,'no horizontal page overflow');
  await order.fill('3');await order.dispatchEvent('change');assert.equal(await output.locator('tbody tr').count(),0,'order change clears results');assert.equal(await page.locator('[data-action="specular-csv"]').isDisabled(),true);
  await order.fill('2');await order.dispatchEvent('change');await start.click();await output.locator('tbody tr').first().waitFor({timeout:30000});
  const x=page.locator('[data-path="source.position.x"]');await x.fill('0');await x.dispatchEvent('change');
  await page.waitForFunction(()=>document.querySelector('[data-action="specular-start"]').disabled);
  assert.equal(await output.locator('tbody tr').count(),0,'scene edit clears results');
  await x.fill('2');await x.dispatchEvent('change');await page.waitForFunction(()=>!document.querySelector('[data-action="specular-start"]').disabled);
  await order.fill('40');await order.dispatchEvent('change');await page.evaluate(()=>{document.querySelector('[data-action=specular-start]').click();document.querySelector('[data-action=specular-cancel]').click()});assert.equal(await cancel.isDisabled(),true);
  assert.match(await output.innerText(),lang==='en'?/cancelled/i:/abgebrochen/i);
  assert.deepEqual(errors,[]);console.log(JSON.stringify({browser:name,lang,width,result:'pass'}));await context.close();
 }
 await browser.close();
}}finally{server.close()}
