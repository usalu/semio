import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit}=await import('playwright');
function fixture(){const rate=24000,n=rate*20,b=Buffer.alloc(44+2*n);b.write('RIFF',0);b.writeUInt32LE(b.length-8,4);b.write('WAVEfmt ',8);b.writeUInt32LE(16,16);b.writeUInt16LE(1,20);b.writeUInt16LE(1,22);b.writeUInt32LE(rate,24);b.writeUInt32LE(rate*2,28);b.writeUInt16LE(2,32);b.writeUInt16LE(16,34);b.write('data',36);b.writeUInt32LE(n*2,40);return b}
const root=resolve(process.argv[2]??'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try{for(const [family,type] of Object.entries({chromium,webkit})){
 const browser=await type.launch(family==='chromium'?{channel:'chromium',headless:true}:{headless:true});
 for(const [locale,width] of [['en',1280],['de',320]]){
  const context=await browser.newContext({locale,viewport:{width,height:720}}),page=await context.newPage(),errors=[];
  page.on('pageerror',error=>errors.push(error.message));
  await page.goto('http://127.0.0.1:'+server.address().port+'/');await page.locator('[data-file="audio"]').setInputFiles({name:'pulses.wav',mimeType:'audio/wav',buffer:fixture()});
  await page.locator('[data-select="mode"]').selectOption('dry');
  const range=page.locator('[data-clip-position]'),loop=page.locator('[data-clip-loop]'),play=page.locator('[data-action="play"]');
  await range.waitFor();await range.evaluate(el=>globalThis.originalClipRange=el);await range.focus();await page.keyboard.press('ArrowRight');
  assert.equal(await range.evaluate(el=>document.activeElement===el),true,'paused seek keeps focus');
  await page.keyboard.press('ArrowRight');assert.equal(Number(await range.inputValue()),.2,'repeated arrows move slider');assert.equal(await range.evaluate(el=>el===globalThis.originalClipRange),true,'paused seek preserves input identity');
  await play.click();await page.waitForFunction(()=>['Playing','Wiedergabe läuft'].includes(document.querySelector('[data-player-status]').textContent));
  await range.evaluate(el=>globalThis.originalClipRange=el);
  await range.focus();await page.keyboard.press('ArrowRight');
  await page.waitForFunction(()=>document.activeElement===document.querySelector('[data-clip-position]'));
  for(let i=0;i<10;i++)await page.keyboard.press('ArrowRight');
  assert.equal(await range.evaluate(el=>document.activeElement===el),true,'playing seek keeps focus');
  assert.equal(await range.evaluate(el=>el===globalThis.originalClipRange),true,'seek preserves native input identity');
  await loop.evaluate(el=>globalThis.originalClipLoop=el);
  await loop.focus();await page.keyboard.press('Space');assert.equal(await loop.isChecked(),true);
  await page.waitForFunction(()=>document.activeElement===document.querySelector('[data-clip-loop]'));
  await page.keyboard.press('Space');assert.equal(await loop.isChecked(),false,'repeated loop toggle stays keyboard accessible');
  assert.equal(await loop.evaluate(el=>document.activeElement===el),true,'loop retains focus');
  assert.equal(await loop.evaluate(el=>el===globalThis.originalClipLoop),true,'loop preserves native input identity');
  await range.focus();await page.keyboard.press('End');
  assert.equal(await range.evaluate(el=>document.activeElement===el&&el===globalThis.originalClipRange),true,'seeking to the end preserves focus and identity');
  assert.equal(Number(await range.inputValue()),20);
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({family,locale,width,passed:true}));await context.close();
 }await browser.close();
}}finally{server.close()}
