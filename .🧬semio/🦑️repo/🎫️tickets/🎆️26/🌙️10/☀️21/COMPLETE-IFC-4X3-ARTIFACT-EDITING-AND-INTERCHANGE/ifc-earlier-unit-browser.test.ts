import {expect,test} from 'bun:test';
import {chromium} from 'playwright';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,'🗑️generated/ifc-earlier-unit-a'));
const fixture=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc');
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts')).href);
test('official project units and explicit/ambiguous fallbacks retain exact native IFC',async()=>{
 const original=await readFile(fixture,'utf8'),explicit=original.replace("#54=IFCQUANTITYLENGTH('Depth',$,$,250.);","#54=IFCQUANTITYLENGTH('Depth',$,#15,250.);"),ambiguous=original.replace('#14=IFCUNITASSIGNMENT((#15,#16,#17));','#14=IFCUNITASSIGNMENT((#15,#16,#17,#999999));').replace('#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);','#15=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n#999999=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);');
 const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
 try{for(const [text,expected,german] of [[original,'Project unit: mm','Projekteinheit: mm'],[explicit,'Explicit unit: mm','Explizite Einheit: mm'],[ambiguous,'Project unit unresolved','Projekteinheit ungeklärt']] as const){
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(15000);const errors:string[]=[];page.on('pageerror',e=>errors.push(String(e)));
  await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#file').setInputFiles({name:'slab.ifc',mimeType:'application/x-ifc',buffer:Buffer.from(text)});await page.waitForFunction(()=>!(document.querySelector('#entity') as HTMLSelectElement).disabled);await page.locator('#entity').selectOption('44');await page.locator('#inspect-properties').click();await page.locator('#property-selector option').first().waitFor({state:'attached'});
  for(const [name,unit,value] of [['Depth',expected,'250'],['NetArea','Project unit: m²','25.749999999991743'],['NetVolume','Project unit: m³','6.437500000000378']]){const opts=page.locator('#property-selector option');let key='';for(let i=0;i<await opts.count();i++)if((await opts.nth(i).textContent())?.includes(name))key=await opts.nth(i).getAttribute('value')??'';expect(key).not.toBe('');await page.locator('#property-selector').selectOption(key);expect(await page.locator('#property-type').textContent()).toContain(unit);expect(await page.locator('#property-value').inputValue()).toBe(value);expect(await page.locator('#property-value').getAttribute('readonly')).not.toBeNull();}
  const options=page.locator('#property-selector option');let depth='';for(let i=0;i<await options.count();i++)if((await options.nth(i).textContent())?.includes('Depth'))depth=await options.nth(i).getAttribute('value')??'';await page.locator('#property-selector').selectOption(depth);await page.locator('#language').selectOption('de');expect(await page.locator('#property-type').textContent()).toContain(german);const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile((await download.path())!)).toEqual(Buffer.from(text));expect(errors).toEqual([]);await page.close();
 }}finally{await browser.close();await closeStaticSite(server)}
},60000);
