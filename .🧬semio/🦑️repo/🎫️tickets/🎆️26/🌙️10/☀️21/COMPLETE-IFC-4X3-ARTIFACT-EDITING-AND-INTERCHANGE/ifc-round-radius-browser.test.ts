import {expect,test} from 'bun:test';
import {readFile,writeFile} from 'node:fs/promises';
import {resolve,join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
import {roundRadiusFixture} from './ifc-round-radius-fixture.ts';
import {inspectStandaloneIfcPages} from './ifc-standalone-inventory.ts';
import {captureIfcViewport} from './ifc-viewport-raster.ts';
const directory=process.env.IFC_POC_TEST_DIR;if(!directory)throw Error('Set IFC_POC_TEST_DIR');
const host=resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts');
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
test('private round-column radius and height edit atomically, localize and survive exact native history',async()=>{
 const pin=process.env.IFC_POC_TEST_MANIFEST;if(pin)expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);
 const input=Buffer.from(await roundRadiusFixture()),{server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(7500);
 const save=async()=>{const [f]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);return readFile((await f.path())!);};
 await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#file').setInputFiles({name:'round-column.ifc',mimeType:'application/x-ifc',buffer:input});await page.locator('#entity option[value="21"]').waitFor({state:'attached'});await page.locator('#entity').selectOption('21');await page.locator('#inspect-geometry').click();
 const height=page.locator('#extrusion-depth'),radius=page.getByLabel('Radius (model units)',{exact:true});await height.waitFor({state:'visible'});await radius.waitFor({state:'visible',timeout:3000});expect(await height.inputValue()).toBe('3');expect(await radius.inputValue()).toBe('0.2');
 await page.locator('#extrusion-apply').click();await page.waitForFunction(()=>!(document.querySelector('#extrusion-depth') as HTMLInputElement).disabled);expect(await page.locator('#undo').isEnabled()).toBe(false);expect(await save()).toEqual(input);
 await radius.fill('0.25');await page.locator('#entity').selectOption('107');await page.locator('#diagnostic-navigation-confirm[open]').waitFor();await page.locator('#diagnostic-navigation-keep').click();expect(await page.locator('#entity').inputValue()).toBe('21');expect(await radius.inputValue()).toBe('0.25');
 await page.locator('#entity').selectOption('107');await page.locator('#diagnostic-navigation-confirm[open]').waitFor();await page.locator('#diagnostic-navigation-discard').click();expect(await page.locator('#entity').inputValue()).toBe('107');
 await page.locator('#entity').selectOption('21');await page.locator('#inspect-geometry').click();await radius.waitFor({state:'visible'});expect(await radius.inputValue()).toBe('0.2');
 const before=await captureIfcViewport(page.locator('#view'));

 await height.fill('4');await radius.fill('0');await page.locator('#extrusion-apply').click();await page.waitForFunction(()=>!(document.querySelector('#extrusion-depth') as HTMLInputElement).disabled);expect(await page.locator('#undo').isEnabled()).toBe(false);expect(await save()).toEqual(input);
 await height.fill('4');await radius.fill('0.3');await page.locator('#language').selectOption('de');expect(await page.getByLabel('Radius (Modelleinheiten)',{exact:true}).inputValue()).toBe('0.3');expect(await height.inputValue()).toBe('4');
 await page.locator('#extrusion-apply').click();await page.waitForFunction(()=>!(document.querySelector('#undo') as HTMLButtonElement).disabled);const after=await save();expect(await captureIfcViewport(page.locator('#view'))).not.toBe(before);
 expect(after.toString()).toBe(input.toString().replace('#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.2);','#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.3);').replace('#18=IFCEXTRUDEDAREASOLID(#17,$,#3,3.);','#18=IFCEXTRUDEDAREASOLID(#17,$,#3,4.);'));
 await writeFile(join(import.meta.dirname,'🗑️generated/ifc-round-radius-export.ifc'),after);await page.locator('#undo').click();expect(await save()).toEqual(input);expect(await page.getByLabel('Radius (Modelleinheiten)',{exact:true}).inputValue()).toBe('0.2');expect(await height.inputValue()).toBe('3');
 await page.locator('#redo').click();expect(await save()).toEqual(after);expect(await page.getByLabel('Radius (Modelleinheiten)',{exact:true}).inputValue()).toBe('0.3');expect(await height.inputValue()).toBe('4');
 const reopened=await browser.newPage();await reopened.goto(origin);await reopened.locator('#language').selectOption('en');await reopened.locator('#editor').waitFor({state:'visible'});await reopened.locator('#file').setInputFiles({name:'edited.ifc',mimeType:'application/x-ifc',buffer:after});await reopened.locator('#entity option[value="21"]').waitFor({state:'attached'});await reopened.locator('#entity').selectOption('21');await reopened.locator('#inspect-geometry').click();await reopened.getByLabel('Radius (model units)',{exact:true}).waitFor({state:'visible'});expect(await reopened.getByLabel('Radius (model units)',{exact:true}).inputValue()).toBe('0.3');expect(await reopened.locator('#extrusion-depth').inputValue()).toBe('4');await reopened.close();
 }finally{await browser.close();await closeStaticSite(server);}
 if(pin)expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);
},60000);

test('equivalent numeric formatting is consumed after no-op apply',async()=>{
 const input=Buffer.from(await roundRadiusFixture()),{server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{const page=await browser.newPage({acceptDownloads:true});await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#file').setInputFiles({name:'round.ifc',mimeType:'application/x-ifc',buffer:input});await page.locator('#entity option[value="21"]').waitFor({state:'attached'});await page.locator('#entity').selectOption('21');await page.locator('#inspect-geometry').click();const radius=page.getByLabel('Radius (model units)',{exact:true});await radius.waitFor({state:'visible'});await radius.fill('0.20');await page.locator('#extrusion-apply').click();await page.waitForFunction(()=>!(document.querySelector('#extrusion-depth') as HTMLInputElement).disabled);expect(await radius.inputValue()).toBe('0.2');expect(await page.locator('#undo').isEnabled()).toBe(false);const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile(await download.path())).toEqual(input);await page.locator('#entity').selectOption('107');expect(await page.locator('#entity').inputValue()).toBe('107');expect(await page.locator('#diagnostic-navigation-confirm').isHidden()).toBe(true);
 }finally{await browser.close();await closeStaticSite(server);}
},60000);

test('unchanged equivalent spelling is consumed with the other dimension edit',async()=>{
 const input=Buffer.from(await roundRadiusFixture()),{server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{for(const which of ['height','radius']){const page=await browser.newPage({acceptDownloads:true});await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#file').setInputFiles({name:'round.ifc',mimeType:'application/x-ifc',buffer:input});await page.locator('#entity option[value="21"]').waitFor({state:'attached'});await page.locator('#entity').selectOption('21');await page.locator('#inspect-geometry').click();
 const radius=page.getByLabel('Radius (model units)',{exact:true}),height=page.locator('#extrusion-depth');await radius.waitFor({state:'visible'});await radius.fill(which==='height'?'0.20':'0.3');await height.fill(which==='height'?'4':'3.0');await page.locator('#extrusion-apply').click();await page.waitForFunction(()=>!(document.querySelector('#undo') as HTMLButtonElement).disabled);expect(await radius.inputValue()).toBe(which==='height'?'0.2':'0.3');expect(await height.inputValue()).toBe(which==='height'?'4':'3');
 const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);const actual=await readFile(await download.path());const expected=which==='height'?input.toString().replace('#18=IFCEXTRUDEDAREASOLID(#17,$,#3,3.);','#18=IFCEXTRUDEDAREASOLID(#17,$,#3,4.);'):input.toString().replace('#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.2);','#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.3);');expect(actual.toString()).toBe(expected);await page.locator('#entity').selectOption('107');expect(await page.locator('#entity').inputValue()).toBe('107');expect(await page.locator('#diagnostic-navigation-confirm').isHidden()).toBe(true);await page.close();}
 }finally{await browser.close();await closeStaticSite(server);}
},60000);
