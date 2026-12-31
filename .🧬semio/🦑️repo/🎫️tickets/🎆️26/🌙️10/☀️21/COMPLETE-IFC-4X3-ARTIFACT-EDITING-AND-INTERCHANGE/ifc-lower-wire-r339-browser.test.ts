/** 🌐 Verifies fixture-bounded source lines in the isolated R339 package. */
import {expect,test} from 'bun:test';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
import {root} from './ifc-straight-sectioned-solid-fixture.ts';
const directory=resolve(process.env.IFC_POC_TEST_DIR!),fixture=resolve(root,'🧪️fixtures/official/cube-advanced-brep.ifc');
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts')).href);
test('original selected side wire is visible, cancellable and leaves source unchanged',async()=>{
 const bytes=await readFile(fixture),{origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
 try{const page=await browser.newPage({viewport:{width:1024,height:900},acceptDownloads:true});page.setDefaultTimeout(20000);
 await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#file').setInputFiles(fixture);
 await page.locator('#entity-search:enabled').fill('181');await page.locator('#entity option[value="181"]').waitFor({state:'attached'});await page.locator('#entity').selectOption('181');
 await page.locator('#lower-wire-show:visible').waitFor();await page.evaluate(()=>{(document.querySelector('#lower-wire-show') as HTMLButtonElement).click();(document.querySelector('#lower-wire-stop') as HTMLButtonElement).click();});
 await page.waitForFunction(()=>document.querySelector('#lower-wire-status')?.textContent?.includes('cancelled'));
 const before=await page.locator('#view').screenshot();await page.locator('#lower-wire-show').focus();await page.keyboard.press('Enter');await page.waitForFunction(()=>document.querySelector('#lower-wire-status')?.textContent?.includes('#49, #61, #57, #53'));await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
 const after=await page.locator('#view').screenshot();expect(after.equals(before)).toBe(false);const cyan=await page.locator('#view').evaluate((canvas:HTMLCanvasElement)=>{const pixels=canvas.getContext('2d')!.getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=0;i<pixels.length;i+=4)if(pixels[i]===0&&pixels[i+1]===216&&pixels[i+2]===232&&pixels[i+3]===255)count++;return count;});expect(cyan).toBeGreaterThan(20);const status=await page.locator('#lower-wire-status').textContent();expect(status).toContain('#131, #179, #163, #147');expect(status).toContain('Trim and solid unvalidated');expect(status).toContain('Curves #48, #60, #56, #52');expect(status).toContain('vertices #30, #36, #34, #32');expect(status).toContain('surfaces #122, #170, #154, #138');expect(await page.locator('#focus-selection').isEnabled()).toBe(true);await page.locator('#focus-selection').click();
 await page.locator('#diagnostics summary').click();await page.waitForFunction(()=>!!document.querySelector('#diagnostic-rows')?.textContent?.trim());expect(await page.locator('#diagnostic-rows').textContent()).toContain('IFCADVANCEDBREP');
 const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile(await download.path())).toEqual(bytes);
 await page.locator('#language').selectOption('de');expect(await page.locator('#lower-wire-status').textContent()).toContain('Trimmung und Körper nicht geprüft');
 await page.locator('#entity-search').fill('21');await page.locator('#entity option[value="21"]').waitFor({state:'attached'});await page.locator('#entity').selectOption('21');expect(await page.locator('#lower-wire-show').isHidden()).toBe(true);await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));expect((await page.locator('#view').screenshot()).equals(after)).toBe(false);
 const modified=bytes.toString().replace('0.00001','0.00002');await page.locator('#file').setInputFiles({name:'modified.ifc',mimeType:'application/octet-stream',buffer:Buffer.from(modified)});await page.waitForFunction(()=>document.querySelector('#document-filename')?.textContent?.includes('modified.ifc'));await page.locator('#entity-search:enabled').fill('181');await page.locator('#entity option[value="181"]').waitFor({state:'attached'});await page.locator('#entity').selectOption('181');await page.locator('#lower-wire-show').click();await page.waitForFunction(()=>document.querySelector('#lower-wire-status')?.textContent?.includes('nicht verfügbar'));
 }finally{await browser.close();await closeStaticSite(server);}
},60000);
