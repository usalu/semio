import {expect,test} from 'bun:test';
import {chromium} from 'playwright';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,'🗑️generated/ifc-quantity-display-a'));
const fixture=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc');
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts')).href);
test('quantity decimal display is exact in English and German without changing export',async()=>{
 const original=await readFile(fixture,'utf8'),zero=original.replace("#54=IFCQUANTITYLENGTH('Depth',$,$,250.);","#54=IFCQUANTITYLENGTH('Depth',$,$,-0.);"),extreme=original.replace("#54=IFCQUANTITYLENGTH('Depth',$,$,250.);","#54=IFCQUANTITYLENGTH('Depth',$,$,123.E-100);");
 const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
 try{for(const [source,depth] of [[original,'250'],[zero,'-0'],[extreme,'1.23e-98']] as const){
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(15000);const errors:string[]=[];page.on('pageerror',e=>errors.push(String(e)));
  await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#file').setInputFiles({name:'slab.ifc',mimeType:'application/x-ifc',buffer:Buffer.from(source)});await page.waitForFunction(()=>!(document.querySelector('#entity') as HTMLSelectElement).disabled);await page.locator('#entity').selectOption('44');await page.locator('#inspect-properties').click();await page.locator('#property-selector option').first().waitFor({state:'attached'});
  for(const [name,value] of [['Depth',depth],['NetArea','25.749999999991743'],['NetVolume','6.437500000000378']]){const opts=page.locator('#property-selector option');let key='';for(let i=0;i<await opts.count();i++)if((await opts.nth(i).textContent())?.includes(name))key=await opts.nth(i).getAttribute('value')??'';expect(key).not.toBe('');await page.locator('#property-selector').selectOption(key);expect(await page.locator('#property-value').inputValue()).toBe(value);expect(await page.locator('#property-value').getAttribute('readonly')).not.toBeNull();}
  await page.locator('#language').selectOption('de');expect(await page.locator('#property-value').inputValue()).toBe('6.437500000000378');expect(await page.locator('#property-type').textContent()).toContain('Gelesener Dezimalwert');const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile((await download.path())!)).toEqual(Buffer.from(source));expect(errors).toEqual([]);await page.close();
 }}finally{await browser.close();await closeStaticSite(server)}
},60000);
