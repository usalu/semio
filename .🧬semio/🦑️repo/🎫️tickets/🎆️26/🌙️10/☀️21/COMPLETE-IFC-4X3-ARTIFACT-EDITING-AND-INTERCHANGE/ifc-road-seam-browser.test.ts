/** 🛣️ Tests the original Road and HVAC seam previews and exact export. */
import {expect,test} from 'bun:test';
import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
import {inspectStandaloneIfcPages} from './ifc-standalone-inventory.ts';
const directory=resolve(process.env.IFC_POC_TEST_DIR??''),pin=process.env.IFC_POC_TEST_MANIFEST,fixtures=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert');
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts')).href);
for(const row of [{file:'Infra-Road.ifc',hash:'a3cb29433d7176bd31ff7535a596b5d7cd4eb7f2fb0eb6eee451612063c1f167',id:'553',finding:'480'},{file:'Building-Hvac.ifc',hash:'22891586f153793d098811caec8a510cd404f6c2f1979fb329eeeebc3f475642',id:'99',finding:'108'}])test(`${row.file}: honest seam status and byte-exact export`,async()=>{
 if(!pin)throw Error('Provide inventory pin');expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);const input=await readFile(resolve(fixtures,row.file));expect(createHash('sha256').update(input).digest('hex')).toBe(row.hash);const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});page.setDefaultTimeout(10000);await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#file').setInputFiles({name:row.file,mimeType:'application/octet-stream',buffer:input});await page.waitForFunction(()=>!(document.querySelector('#entity-search') as HTMLInputElement).disabled);await page.locator('#entity-search').fill('#'+row.id);await page.locator('#entity').selectOption(row.id);const focus=page.locator('#focus-selection');expect(await focus.isEnabled()).toBe(true);
  await focus.click();await page.locator('#view').evaluate(async(c:HTMLCanvasElement)=>{await new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())));const p=c.getContext('2d')!.getImageData(0,0,c.width,c.height).data;let count=0;for(let i=3;i<p.length;i+=4)if(p[i])count++;if(count<100)throw Error('missing painted body')});
  await page.locator('#diagnostics summary').click();const entry=page.locator('#diagnostic-rows li').filter({hasText:'#'+row.finding});await entry.waitFor({state:'visible'});expect(await entry.textContent()).toMatch(/Warning.*(repair|split|collinear|degenerate)/i);const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile((await download.path())!)).toEqual(input);
 }finally{await browser.close();await closeStaticSite(server)}expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
},60000);
