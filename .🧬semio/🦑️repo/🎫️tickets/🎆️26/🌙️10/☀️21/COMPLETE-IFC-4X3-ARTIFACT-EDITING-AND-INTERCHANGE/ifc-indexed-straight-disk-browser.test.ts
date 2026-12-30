/** 🧭 Checks native mapped and placed indexed swept-disk previews and exact source export. */
import {expect,test} from 'bun:test';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
import {sweptDiskFixture} from './ifc-straight-swept-disk-fixture.ts';
import {inspectStandaloneIfcPages} from './ifc-standalone-inventory.ts';
const directory=resolve(process.env.IFC_POC_TEST_DIR??''),pin=process.env.IFC_POC_TEST_MANIFEST;
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts')).href);
const original=sweptDiskFixture(true),indexed=original.replace('#4012=IFCPOLYLINE((#4010,#4011));','#4012=IFCINDEXEDPOLYCURVE(#4013,(IFCLINEINDEX((1,2))),.F.);\n#4013=IFCCARTESIANPOINTLIST3D(((0.,0.,0.),(3000.,4000.,0.)),$);');
for(const [kind,text] of [['indexed',indexed],['polyline',original]] as const)test(`placed and mapped ${kind} swept disk renders and preserves exact source`,async()=>{
 if(!pin)throw Error('Provide inventory pin');expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});page.setDefaultTimeout(5000);await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});const input=Buffer.from(text);await page.locator('#file').setInputFiles({name:kind+'.ifc',mimeType:'application/octet-stream',buffer:input});await page.getByText('Ready · 0 diagnostics',{exact:true}).waitFor();
  const painted=async()=>page.locator('#view').evaluate(async(canvas:HTMLCanvasElement)=>{await new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())));const p=canvas.getContext('2d')!.getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=3;i<p.length;i+=4)if(p[i])count++;return count});
  await page.getByRole('button',{name:'Fit view'}).click();expect(await painted()).toBeGreaterThan(500);await page.locator('#entity').selectOption('4003');await page.getByRole('button',{name:'Preview type geometry'}).click();await page.getByText(/Type geometry · #4003/).waitFor();await page.getByRole('button',{name:'Fit view'}).click();expect(await painted()).toBeGreaterThan(500);const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile((await download.path())!)).toEqual(input);
 }finally{await browser.close();await closeStaticSite(server)}expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
},60000);
