import {test,expect} from 'bun:test';
import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
import {inspectStandaloneIfcPages} from './ifc-standalone-inventory.ts';
const directory=process.env.IFC_POC_TEST_DIR,pin=process.env.IFC_POC_TEST_MANIFEST,root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),host=resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts'),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const hashes={degrees:'b4c65fc8d8366b44f7da5963015b0b87a9b8f744327a0d37d47aff54a446b9b5',radians:'07cb59808345aade896ff0b063f5c1f5c823beb6b4477998833d242c73b63547'};
const conform=(s:string)=>s.replace('#159= IFCTRIMMEDCURVE(#158,(IFCPARAMETERVALUE(0.0)),(IFCPARAMETERVALUE(790.569415042095)),.F.,.PARAMETER.);','#159= IFCTRIMMEDCURVE(#158,(IFCPARAMETERVALUE(0.0)),(IFCPARAMETERVALUE(790.569415042095)),.T.,.PARAMETER.);').replace('#160= IFCCOMPOSITECURVESEGMENT(.CONTINUOUS.,.T.,#159);','#160= IFCCOMPOSITECURVESEGMENT(.CONTINUOUS.,.F.,#159);');
test('conforming and recovered original degree and radian sectors render with exact exports',async()=>{
 if(!directory||!pin||!/^[a-f0-9]{64}$/.test(pin))throw Error('Authenticated package and manifest required');expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{for(const unit of ['degrees','radians'] as const){const original=await readFile(resolve(root,`🧪️fixtures/official/curve-parameters-in-${unit}.ifc`)),modified=Buffer.from(conform(original.toString())),sha=(b:Buffer)=>createHash('sha256').update(b).digest('hex');expect(sha(modified)).toBe(hashes[unit]);
  for(const [label,input] of [['conforming',modified],['original',original]] as const){const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});try{
   await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#file').setInputFiles({name:`${unit}-${label}.ifc`,mimeType:'application/octet-stream',buffer:input});await page.waitForFunction(()=>/^Ready/.test(document.querySelector('#status')?.textContent??''));
   await page.locator('#entity').selectOption('180');await page.getByRole('combobox',{name:'View direction'}).selectOption({label:'Top (XY)'});await page.getByRole('button',{name:'Fit view'}).click();await page.waitForFunction(()=>!(document.querySelector('#download-preview') as HTMLButtonElement).disabled);
   const raster=await page.locator('#view').evaluate(async(canvas:HTMLCanvasElement)=>{await new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())));const p=canvas.getContext('2d')!.getImageData(0,0,canvas.width,canvas.height).data;let selected=0;for(let i=0;i<p.length;i+=4)if(p[i]!>220&&p[i+1]!>150&&p[i+2]!<170&&p[i+3]!>0)selected++;return{selected};});
   await page.locator('#diagnostics').evaluate((node:HTMLDetailsElement)=>{node.open=true;node.dispatchEvent(new Event('toggle'));});const rows=await page.locator('#diagnostic-rows').textContent()??'';
   expect(raster.selected).toBeGreaterThan(100);expect(rows.includes('geometry.unsupported-product')).toBe(false);const recovery=page.locator('#diagnostic-rows li').filter({hasText:'geometry.profile-orientation-recovered'});expect(await recovery.count()).toBe(label==='original'?1:0);if(label==='original'){const row=await recovery.textContent()??'';for(const id of ['#180','#159','#160'])expect(row.includes(id)).toBe(true);}
   const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile(await download.path())).toEqual(input);console.log(JSON.stringify({unit,label,sha256:sha(input),raster,diagnostics:rows}));
  }finally{await page.close();}}
 }}finally{await browser.close();await closeStaticSite(server);}expect((await inspectStandaloneIfcPages(resolve(directory))).sha256).toBe(pin);
},60000);
