import {expect,test} from 'bun:test';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
const directory=process.env.IFC_POC_TEST_DIR;if(!directory)throw Error('Set IFC_POC_TEST_DIR');
const host=resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts');
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
test('unrepresentable round creation refuses without altering native bytes',async()=>{
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{const page=await browser.newPage({acceptDownloads:true});const save=async()=>{const [f]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);return readFile(await f.path());};await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#new-edition').selectOption('IFC4X3_ADD2');await page.locator('#new-document').click();const before=await save();await page.locator('#wall-authoring summary').click();await page.locator('#prism-kind').selectOption('round-column');await page.getByLabel('Radius (m)',{exact:true}).fill('0.2');await page.locator('#wall-height').fill('3');await page.locator('#wall-x').fill('1e20');await page.locator('#wall-create').click();await page.waitForFunction(()=>!(document.querySelector('#prism-kind') as HTMLSelectElement).disabled);expect(await page.locator('#undo').isEnabled()).toBe(false);expect(await page.locator('#status').textContent()).toContain('cannot be safely displayed');expect(await save()).toEqual(before);
 }finally{await browser.close();await closeStaticSite(server);}
},60000);
