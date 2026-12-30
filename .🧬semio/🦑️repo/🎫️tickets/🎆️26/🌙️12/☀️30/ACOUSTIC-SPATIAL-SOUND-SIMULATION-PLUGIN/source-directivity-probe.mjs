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
 const launch=name==='chromium'?{channel:'chromium',headless:true}:{headless:true};
 if(name==='firefox' && process.argv[3])launch.env={...process.env,CFFIXED_USER_HOME:resolve(process.argv[3])};
 const browser=await type.launch(launch);
 try {
  const locale=process.env.ACOUSTIC_TEST_LOCALE||'en',context=await browser.newContext({locale,viewport:{width:1280,height:720},acceptDownloads:true}),page=await context.newPage(),errors=[];
  page.on('pageerror', e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.address().port+'/');
  const pattern=page.locator('[data-select="sourceDirectivity"]'),heading=page.locator('[data-path="source.heading"]');await pattern.waitFor();
  assert.equal(await pattern.inputValue(),'omni');assert.equal(await heading.inputValue(),'0');
  async function commit(control,value){const before=await readLedger(page);await control.fill(String(value));await control.dispatchEvent('change');await waitLedger(page,r=>r?.revision>(before?.revision??0),'field edit');await page.waitForFunction(()=>!/Saving room|Raumänderung wird gespeichert/.test(document.querySelector('.topbar [role=status]').textContent))}
  async function download(action){const p=page.waitForEvent('download');await page.locator('[data-action="'+action+'"]').click();const file=await p;return csvParse(await readFile(await file.path(),'utf8'))}
  let before=await readLedger(page);await pattern.focus();await page.keyboard.press('ArrowDown');await waitLedger(page,r=>r?.revision>(before?.revision??0),'cardioid');await page.waitForFunction(()=>!/Saving room|Raumänderung wird gespeichert/.test(document.querySelector('.topbar [role=status]').textContent));
  assert.equal(await pattern.inputValue(),'cardioid');assert.equal(await pattern.evaluate(el=>document.activeElement===el),true);
  await commit(heading,90);assert.equal(await page.locator('[data-source-cone]').count(),1);
  const forwardLine=page.locator('[data-source-cone] line');assert.ok(Number(await forwardLine.getAttribute('x2'))>Number(await forwardLine.getAttribute('x1')));
  const forward=(await download('arrival-export'))[0];assert.ok(Number(forward['relative energy'])>0);
  await commit(heading,-90);const backwardLine=page.locator('[data-source-cone] line');assert.ok(Number(await backwardLine.getAttribute('x2'))<Number(await backwardLine.getAttribute('x1')));const backward=(await download('arrival-export'))[0];
  assert.ok(Math.abs(Number(backward['relative energy'])/Number(forward['relative energy'])-0.0001)<1e-10,JSON.stringify({forward,backward}));
  await page.locator('[data-action="view-3d"]').click();assert.equal(await page.locator('[data-source-cone]').count(),1);
  await page.reload();assert.equal(await heading.inputValue(),'-90');assert.equal(await pattern.inputValue(),'cardioid');
  await commit(page.locator('[data-path="source.position.y"]'),4.5);
  await page.locator('[data-select="coverageResolution"]').selectOption('8');
  await page.locator('[data-action="coverage-run"]').click();await page.waitForFunction(()=>!document.querySelector('[data-action="coverage-export"]').disabled,null,{timeout:30000});
  const coverage=await download('coverage-export'),levels=coverage.map(row=>Number(row['direct level (dB re unit source at 1 m)']));
  assert.ok(levels.every(Number.isFinite));assert.ok(Math.min(...levels)<-35,JSON.stringify(levels));
  before=await readLedger(page);await page.locator('[data-action="add-source"]').click();await waitLedger(page,r=>r?.revision>(before?.revision??0),'new source');
  assert.equal(await heading.inputValue(),'0');assert.equal(await pattern.inputValue(),'omni');
  assert.deepEqual(errors,[]);console.log(JSON.stringify({browser:name,locale,forward:Number(forward['relative energy']),backward:Number(backward['relative energy']),floor:Math.min(...levels),passed:true}));await context.close();
 } finally {await browser.close()}
} finally {server.close()}
