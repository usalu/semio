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
 const name=process.env.ACOUSTIC_TEST_BROWSER||'chromium',type={chromium,webkit,firefox}[name];if(!type)throw Error('Unknown browser');
 const launch=name==='chromium'?{channel:'chromium',headless:true}:{headless:true};if(name==='firefox' && process.argv[3])launch.env={...process.env,CFFIXED_USER_HOME:resolve(process.argv[3])};
 const browser=await type.launch(launch);
 try {
  const locale=process.env.ACOUSTIC_TEST_LOCALE||'en',context=await browser.newContext({locale,viewport:{width:locale==='de'?320:1280,height:720},acceptDownloads:true}),page=await context.newPage(),errors=[];
  page.setDefaultTimeout(10000);page.on('pageerror', e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.address().port+'/',{waitUntil:'domcontentloaded',timeout:30000});
  const humidity=page.locator('[data-path="room.relativeHumidity"]'),toggle=page.locator('[data-air-absorption]');await humidity.waitFor();assert.equal(await humidity.inputValue(),'50');assert.equal(await toggle.isChecked(),false);
  async function edit(control,value){const before=await readLedger(page);await control.fill(String(value));await control.dispatchEvent('change');await waitLedger(page,r=>r?.revision>(before?.revision??0),'field edit');await page.waitForFunction(()=>!/Saving room|Raumänderung wird gespeichert/.test(document.querySelector('.topbar [role=status]').textContent))}
  async function setAir(value){const before=await readLedger(page);await toggle.setChecked(value);await waitLedger(page,r=>r?.revision>(before?.revision??0),'air edit');await page.waitForFunction(()=>!/Saving room|Raumänderung wird gespeichert/.test(document.querySelector('.topbar [role=status]').textContent))}
  async function rows(action){const p=page.waitForEvent('download');await page.locator('[data-action="'+action+'"]').click();const file=await p;return csvParse(await readFile(await file.path(),'utf8'))}
  async function snapshot(){const direct=(await rows('arrival-export'))[0],band=(await rows('csv')).find(row=>row['frequency (Hz)']==='4000');return {energy:Number(direct['energy 4000 Hz (relative)']),rt:Number(band['Sabine RT60 (s)']),coefficient:Number(band['air attenuation (dB/m)'])}}
  await edit(page.locator('[data-path="room.width"]'),80);await edit(page.locator('[data-path="receiver.position.x"]'),70);await edit(humidity,70.5);
  const off=await snapshot();assert.equal(off.coefficient,0);assert.ok(off.energy>0);
  await toggle.focus();await page.keyboard.press('Space');await page.waitForFunction(()=>document.querySelector('[data-air-absorption]').checked);await page.waitForFunction(()=>!/Saving room|Raumänderung wird gespeichert/.test(document.querySelector('.topbar [role=status]').textContent));
  assert.equal(await toggle.evaluate(el=>document.activeElement===el),true);
  const on=await snapshot();assert.ok(on.coefficient>0 && on.energy<off.energy && on.rt<off.rt,JSON.stringify({on,off}));
  await page.locator('[data-fold="bands"] summary').click();
  const airCell=page.locator('[data-fold="bands"] tbody tr').filter({has:page.getByRole('rowheader',{name:'4000',exact:true})}).locator('td').nth(2);
  assert.ok(Number((await airCell.innerText()).replace(',','.'))>0);
  await page.reload({waitUntil:'domcontentloaded'});await page.waitForFunction(()=>document.querySelector('[data-air-absorption]')?.checked && document.querySelector('[data-path="room.relativeHumidity"]')?.value==='70.5');
  await setAir(false);const restored=await snapshot();assert.equal(restored.coefficient,0);assert.equal(restored.energy,off.energy);assert.equal(restored.rt,off.rt);assert.equal(await humidity.inputValue(),'70.5');
  await page.reload({waitUntil:'domcontentloaded'});await page.waitForFunction(()=>document.querySelector('[data-air-absorption]')?.checked===false && document.querySelector('[data-path="room.relativeHumidity"]')?.value==='70.5');
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=document.documentElement.clientWidth+1),true);
  assert.deepEqual(errors,[]);console.log(JSON.stringify({browser:name,locale,off,on,passed:true}));await context.close();
 } finally {await browser.close()}
} finally {server.close()}
