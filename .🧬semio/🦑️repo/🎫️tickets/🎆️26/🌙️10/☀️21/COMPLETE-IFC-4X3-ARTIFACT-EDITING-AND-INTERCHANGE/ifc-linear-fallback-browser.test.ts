import {test,expect} from 'bun:test';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
import {inspectStandaloneIfcPages} from './ifc-standalone-inventory.ts';
const directory=process.env.IFC_POC_TEST_DIR,pin=process.env.IFC_POC_TEST_MANIFEST;
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
const host=resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts');
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
test('authored signal is focused, diagnosed in two locales and exported unchanged',async()=>{
 if(!directory||!pin||!/^[a-f0-9]{64}$/.test(pin))throw Error('Authenticated package and manifest required');
 expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);
 const input=await readFile(resolve(root,'🧪️fixtures/official/linear-placement-of-signal.ifc'));
 expect(createHash('sha256').update(input).digest('hex')).toBe('3c6b97f7a82f1a1d114233702e876f387a03701be0d8a621685e5773ce664c97');
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
  await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});
  await page.locator('#file').setInputFiles({name:'signal.ifc',mimeType:'application/octet-stream',buffer:input});
  await page.waitForFunction(()=>!document.querySelector<HTMLSelectElement>('#entity')?.disabled);
  await page.locator('#entity-search').fill('#3020');
  await page.locator('#entity').selectOption('3020',{timeout:10000});
  const focus=page.locator('#focus-selection');expect(await focus.isEnabled()).toBe(true);await focus.click();
  const selected=await page.locator('#view').evaluate(async(canvas:HTMLCanvasElement)=>{await new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())));const p=canvas.getContext('2d')!.getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=0;i<p.length;i+=4)if(p[i]!>220&&p[i+1]!>150&&p[i+2]!<170&&p[i+3]!>0)count++;return count;});
  expect(selected).toBeGreaterThan(20);
  await page.locator('#diagnostics').evaluate((node:HTMLDetailsElement)=>{node.open=true;node.dispatchEvent(new Event('toggle'));});
  const row=page.locator('#diagnostic-rows li').filter({hasText:'geometry.linear-placement-fallback'}).filter({hasText:'#3020'});
  expect(await row.count()).toBe(1);const text=await row.textContent()??'';expect(text.includes('#3021')&&text.includes('#6303')).toBe(true);
  expect(await row.locator('span').textContent()).toBe('Preview uses the authored Cartesian fallback for linear placement; it is not independently verified.');
  await page.locator('#language').selectOption('de');
  expect(await row.locator('span').textContent()).toBe('Die Vorschau verwendet die angegebene kartesische Ersatzplatzierung; sie wurde nicht unabhängig geprüft.');
  const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);
  expect(await readFile(await download.path())).toEqual(input);console.log(JSON.stringify({selected}));
 }finally{await browser.close();await closeStaticSite(server);}
 expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);
},60000);
