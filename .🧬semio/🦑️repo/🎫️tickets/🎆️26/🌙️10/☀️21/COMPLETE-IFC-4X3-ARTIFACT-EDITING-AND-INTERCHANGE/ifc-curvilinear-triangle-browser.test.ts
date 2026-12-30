import {test,expect} from 'bun:test';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
import {inspectStandaloneIfcPages} from './ifc-standalone-inventory.ts';
const directory=process.env.IFC_POC_TEST_DIR,pin=process.env.IFC_POC_TEST_MANIFEST,root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),host=resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts'),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
test('both official angle-unit files show both supported profiles and retain their bytes',async()=>{
 if(!directory||!pin||!/^[a-f0-9]{64}$/.test(pin))throw Error('Authenticated package and manifest required');
 expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{for(const unit of ['degrees','radians']){const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});try{
  await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});
  const input=await readFile(resolve(root,`🧪️fixtures/official/curve-parameters-in-${unit}.ifc`));
  await page.locator('#file').setInputFiles({name:`${unit}.ifc`,mimeType:'application/octet-stream',buffer:input});await page.waitForFunction(()=>/^Ready/.test(document.querySelector('#status')?.textContent??''));
  await page.getByRole('combobox',{name:'View direction'}).selectOption({label:'Top (XY)'});await page.getByRole('button',{name:'Fit view'}).click();await page.waitForFunction(()=>!(document.querySelector('#download-preview') as HTMLButtonElement).disabled);
  const focus=async(id:string)=>{await page.locator('#entity').selectOption(id);await page.waitForFunction(()=>!(document.querySelector('#download-preview') as HTMLButtonElement).disabled);return page.locator('#view').evaluate(async(canvas:HTMLCanvasElement)=>{await new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())));const p=canvas.getContext('2d')!.getImageData(0,0,canvas.width,canvas.height).data;let filled=0,selected=0,xsum=0;for(let i=0;i<p.length;i+=4){if(p[i+3]!>0)filled++;if(p[i]!>220&&p[i+1]!>150&&p[i+2]!<170&&p[i+3]!>0){selected++;xsum+=(i/4)%canvas.width;}}return{filled,selected,selectedCenter:xsum/selected};});};
  const semicircle=await focus('77'),triangle=await focus('131');expect(semicircle.filled).toBeGreaterThan(1000);expect(semicircle.selected).toBeGreaterThan(100);expect(triangle.selected).toBeGreaterThan(100);expect(Math.abs(semicircle.selectedCenter-triangle.selectedCenter)).toBeGreaterThan(30);
  await page.locator('#diagnostics').evaluate((node:HTMLDetailsElement)=>{node.open=true;node.dispatchEvent(new Event('toggle'));});const rows=await page.locator('#diagnostic-rows').textContent()??'';
  expect(rows.includes('geometry.unsupported-product')).toBe(false);expect(rows.includes('geometry.profile-curve')).toBe(false);const recovery=page.locator('#diagnostic-rows li').filter({hasText:'geometry.profile-orientation-recovered'});expect(await recovery.count()).toBe(1);const recovered=await recovery.textContent()??'';for(const id of ['#180','#159','#160'])expect(recovered.includes(id)).toBe(true);for(const pair of [['#77','#79'],['#131','#133'],['#180','#182']]){const row=page.locator('#diagnostic-rows li').filter({hasText:'geometry.unsupported-item'}).filter({hasText:pair[0]}).filter({hasText:pair[1]});expect(await row.count()).toBe(1);}
  const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile(await download.path())).toEqual(input);
  console.log(JSON.stringify({unit,inputSha256:createHash('sha256').update(input).digest('hex'),semicircle,triangle,diagnostics:rows}));
 }finally{await page.close();}}}finally{await browser.close();await closeStaticSite(server);}
 expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);
},60000);
