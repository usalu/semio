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
 const engines={chromium,webkit,firefox};
 const names=process.env.ACOUSTIC_TEST_BROWSER?[process.env.ACOUSTIC_TEST_BROWSER]:['chromium','webkit'];
 for(const name of names) {
  const type=engines[name];assert.ok(type);
  const options=name==='chromium'?{channel:'chromium',headless:true}:{headless:true};
  if(name==='firefox' && process.argv[3])options.env={...process.env,CFFIXED_USER_HOME:resolve(process.argv[3])};
  const browser=await type.launch(options);
  try {for(const locale of ['en','de']) {
   const context=await browser.newContext({locale,viewport:{width:locale==='en'?1280:320,height:720},acceptDownloads:true}),page=await context.newPage(),errors=[];
   page.on('pageerror', e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.address().port+'/');
   const panel=page.locator('[data-iacc-panel]');await panel.waitFor();
   assert.equal(await panel.locator('[data-iacc-row]').count(),0);assert.equal(await panel.locator('[data-action="iacc-csv"]').count(),0);
   await panel.locator('[data-action="iacc-start"]').focus();await page.keyboard.press('Enter');
   await panel.locator('[data-iacc-row]').first().waitFor({timeout:30000});assert.equal(await panel.locator('[data-iacc-row]').count(),7);
   for(const row of await panel.locator('[data-iacc-row]').all()) {const cells=await row.locator('td').allTextContents();assert.equal(cells.length,6);for(let i=0;i<6;i++)if(cells[i]!=='—'){const value=Number(cells[i].replace(',','.'));assert.ok(i%2===0?value>=0&&value<=1:Math.abs(value)<=1,cells[i])}}
   const promise=page.waitForEvent('download');await panel.locator('[data-action="iacc-csv"]').click();const file=await promise;assert.equal(file.suggestedFilename(),'semio-acoustic-interaural-correlation.csv');const rows=csvParse(await readFile(await file.path(),'utf8'));assert.equal(rows.length,7);assert.deepEqual(rows.columns,['band','frequency_hz','early_iacc','early_lag_ms','late_iacc','late_lag_ms','full_iacc','full_lag_ms','sample_rate_hz','onset_s','duration_s']);assert.equal(rows[0].frequency_hz,'');assert.equal(rows[6].frequency_hz,'4000');assert.equal(rows[0].band,'broadband');assert.ok(rows.slice(1).every(row=>row.band==='octave'));assert.ok(rows.every(row=>Number(row.sample_rate_hz)===48000));
   const keys=['early_iacc','early_lag_ms','late_iacc','late_lag_ms','full_iacc','full_lag_ms'];
   for(let i=0;i<rows.length;i++){const cells=await panel.locator('[data-iacc-row]').nth(i).locator('td').allTextContents();for(let j=0;j<keys.length;j++){const raw=rows[i][keys[j]];if(raw==='')assert.equal(cells[j],'—');else assert.ok(Math.abs(Number(cells[j].replace(',','.'))-Number(raw))<0.000501,JSON.stringify({i,j,raw,shown:cells[j]}))}}
   await page.locator('[data-select="monitor"]').selectOption('1000');assert.equal(await panel.locator('[data-iacc-row]').count(),7);
   const before=await readLedger(page),heading=page.locator('[data-path="receiver.heading"]');await heading.fill('90');await heading.dispatchEvent('change');await waitLedger(page,r=>r?.revision>(before?.revision??0),'heading');await page.waitForFunction(()=>!document.querySelector('[data-iacc-row]'));
   await page.evaluate(()=>{document.querySelector('[data-action="iacc-start"]').click();document.querySelector('[data-action="iacc-cancel"]').click()});assert.equal(await panel.locator('[data-iacc-row]').count(),0);
   if(name==='chromium' && locale==='en') {
    await page.locator('[data-action="reference-capture"]').click();await page.locator('[data-action="audition-reference"]').click();
    await panel.locator('[data-action="iacc-start"]').click();await panel.locator('[data-iacc-row]').first().waitFor({timeout:30000});
    assert.match(await panel.locator('[data-iacc-context]').innerText(),/Reference/);
    await page.locator('[data-action="audition-current"]').click();assert.equal(await panel.locator('[data-iacc-row]').count(),0);
    await page.locator('[data-select="audioScope"]').selectOption('all');await page.locator('[data-mix-key="muted-0"]').click();
    assert.equal(await panel.locator('[data-action="iacc-start"]').isDisabled(),true);
   }
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=document.documentElement.clientWidth+1),true);
   assert.deepEqual(errors,[]);console.log(JSON.stringify({browser:name,locale,passed:true}));await context.close();
  }} finally {await browser.close()}
 }
} finally {server.close()}
