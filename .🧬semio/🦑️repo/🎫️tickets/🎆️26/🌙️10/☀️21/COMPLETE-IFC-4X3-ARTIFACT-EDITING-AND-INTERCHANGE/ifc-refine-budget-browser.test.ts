import {expect,test} from 'bun:test';
import {chromium} from 'playwright';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {duplicateSlab} from './ifc-refine-budget-fixture.ts';
import {captureIfcViewport} from './ifc-viewport-raster.ts';
import {inspectStandaloneIfcPages} from './ifc-standalone-inventory.ts';
const directory=process.env.IFC_POC_TEST_DIR;if(!directory)throw Error('Set IFC_POC_TEST_DIR');
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any');
const host=resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts');
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
test('remaining work-limit findings keep a user-visible route to further refinement',async()=>{
 const pin=process.env.IFC_POC_TEST_MANIFEST;if(pin)expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);
 const source=await readFile(resolve(root,'🧪️fixtures/official/slab-openings.ifc'),'utf8'),input=Buffer.from(duplicateSlab(source));
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{const page=await browser.newPage({acceptDownloads:true});await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});
 await page.locator('#file').setInputFiles({name:'two-slabs.ifc',mimeType:'application/x-ifc',buffer:input});const refine=page.locator('#refine-openings');await refine.waitFor({state:'visible'});await page.locator('#entity').selectOption('303');await page.locator('#view-direction').selectOption('top');const firstStart=performance.now();await refine.click();
 await page.locator('#frame-controls').waitFor({state:'hidden',timeout:30000});await page.waitForFunction(()=>!(document.querySelector('#file') as HTMLInputElement).disabled,null,{timeout:30000});
 await page.locator('#diagnostics').evaluate((node:HTMLDetailsElement)=>{node.open=true;node.dispatchEvent(new Event('toggle'));});
 const rows=page.locator('#diagnostic-rows');await rows.getByText(/geometry\.opening-subtraction/u).first().waitFor({state:'visible',timeout:30000});
 const text=await rows.textContent()??'';expect(text).toContain('#1303');expect(text).toContain('boolean-work-limit');
 const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile(await download.path())).toEqual(input);
 expect(await refine.isVisible()).toBe(true);expect(text).not.toContain('#303');
 const firstMs=performance.now()-firstStart,previous=await captureIfcViewport(page.locator('#view'));
 await refine.click();await page.locator('#cancel').click({timeout:5000});await page.waitForFunction(()=>document.querySelector('#status')?.textContent?.startsWith('Cancelled'));
 expect(await captureIfcViewport(page.locator('#view'))).toEqual(previous);expect(await refine.isEnabled()).toBe(true);
 const secondStart=performance.now();await refine.click();await refine.waitFor({state:'hidden',timeout:30000});await page.locator('#frame-controls').waitFor({state:'hidden',timeout:30000});
 expect(await rows.textContent()).not.toContain('geometry.opening-subtraction');expect(await page.locator('#entity').inputValue()).toBe('303');expect(await page.locator('#view-direction').inputValue()).toBe('top');
 const [download2]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile(await download2.path())).toEqual(input);
 if(pin)expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);console.log(JSON.stringify({firstMs,secondMs:performance.now()-secondStart}));
 }finally{await browser.close();await closeStaticSite(server);}
},60000);

test('hard work cap is visible, localized and cannot retry forever',async()=>{
 const source=await readFile(resolve(root,'🧪️fixtures/official/slab-openings.ifc'),'utf8'),input=Buffer.from(duplicateSlab(source,6));
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(45000);await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});
 await page.locator('#file').setInputFiles({name:'six-slabs.ifc',mimeType:'application/x-ifc',buffer:input});const refine=page.locator('#refine-openings');await refine.waitFor({state:'visible'});
 const times:number[]=[];
 for(let i=0;i<3;i++){const start=performance.now();expect(await refine.isEnabled()).toBe(true);await refine.click();await page.waitForFunction(()=>!(document.querySelector('#file') as HTMLInputElement).disabled,null,{timeout:45000});times.push(performance.now()-start);}
 expect(await refine.isVisible()).toBe(true);expect(await refine.isDisabled()).toBe(true);expect(await refine.textContent()).toBe('Opening preview limit reached');
 await page.locator('#language').selectOption('de');expect(await refine.textContent()).toBe('Grenze der Öffnungsvorschau erreicht');expect(await refine.isDisabled()).toBe(true);
 await page.locator('#diagnostics').evaluate((node:HTMLDetailsElement)=>{node.open=true;node.dispatchEvent(new Event('toggle'));});expect(await page.locator('#diagnostic-rows').textContent()).toContain('boolean-work-limit');
 const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile(await download.path())).toEqual(input);console.log(JSON.stringify({capTimesMs:times}));
 }finally{await browser.close();await closeStaticSite(server);}
},120000);
test('malformed-only opening refusal does not offer unhelpful retries',async()=>{
 const source=await readFile(resolve(root,'🧪️fixtures/official/slab-openings.ifc'),'utf8');
 const changed=source.replace(/(#325\s*=\s*IFCOPENINGELEMENT\([^;]*?#327,)#324/,'$1$');
 expect(changed).not.toBe(source);
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{const page=await browser.newPage();await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});
 await page.locator('#file').setInputFiles({name:'bad-opening.ifc',mimeType:'application/x-ifc',buffer:Buffer.from(changed)});
 await page.waitForFunction(()=>!(document.querySelector('#entity') as HTMLSelectElement).disabled);await page.locator('#diagnostics').evaluate((node:HTMLDetailsElement)=>{node.open=true;node.dispatchEvent(new Event('toggle'));});
 const rows=await page.locator('#diagnostic-rows').textContent()??'';expect(rows).toContain('geometry.opening-subtraction');expect(rows).not.toContain('boolean-work-limit');expect(await page.locator('#refine-openings').isHidden()).toBe(true);
 }finally{await browser.close();await closeStaticSite(server);}
},60000);
