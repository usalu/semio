import {expect,test} from 'bun:test';
import {readFile,writeFile} from 'node:fs/promises';
import {resolve,join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium} from 'playwright';
const directory=process.env.IFC_POC_TEST_DIR;if(!directory)throw Error('Set IFC_POC_TEST_DIR');
const host=resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts');
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
test('blank IFC4.3 authors one private round column and reverses atomically',async()=>{
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{const page=await browser.newPage({acceptDownloads:true});const save=async()=>{const [f]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);return readFile(await f.path());};await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#new-edition').selectOption('IFC4X3_ADD2');await page.locator('#new-document').click();const blank=await save();
 const panel=page.locator('#wall-authoring');await panel.locator('summary').click();await page.locator('#prism-kind').selectOption('round-column',{timeout:3000});
 await page.getByLabel('Radius (m)',{exact:true}).fill('0.2');await page.locator('#wall-height').fill('3');await page.locator('#wall-x').fill('1');await page.locator('#wall-y').fill('2');
 await page.locator('#wall-create').click();await page.waitForFunction(()=>!(document.querySelector('#undo') as HTMLButtonElement).disabled);const after=await save();expect(after.toString()).toContain('IFCCIRCLEPROFILEDEF');expect(after.toString()).toContain('IFCCOLUMN');await writeFile(join(import.meta.dirname,'🗑️generated/ifc-round-column-create.ifc'),after);
 const chosen=await page.locator('#entity').inputValue();expect(chosen).not.toBe('');
 await page.locator('#inspect-geometry').click();const radius=page.getByLabel('Radius (model units)',{exact:true}),height=page.locator('#extrusion-depth');await radius.waitFor({state:'visible'});expect(await radius.inputValue()).toBe('0.2');expect(await height.inputValue()).toBe('3');
 await radius.fill('0.3');await height.fill('4');await page.locator('#extrusion-apply').click();await page.waitForFunction(()=>!(document.querySelector('#extrusion-depth') as HTMLInputElement).disabled);const edited=await save();expect(edited).not.toEqual(after);
 await page.locator('#undo').click();await page.waitForFunction(()=>!(document.querySelector('#redo') as HTMLButtonElement).disabled);expect(await save()).toEqual(after);
 await page.locator('#undo').click();await page.waitForFunction(()=>!(document.querySelector('#redo') as HTMLButtonElement).disabled);expect(await save()).toEqual(blank);
 await page.locator('#redo').click();await page.waitForFunction(()=>!(document.querySelector('#undo') as HTMLButtonElement).disabled);expect(await save()).toEqual(after);
 await page.locator('#redo').click();await page.waitForFunction(()=>(document.querySelector('#redo') as HTMLButtonElement).disabled);expect(await save()).toEqual(edited);
 }finally{await browser.close();await closeStaticSite(server);}
},60000);

test('round creation targets selected millimetre storey with converted native dimensions',async()=>{
 const source=await readFile(new URL('./ifc-prism-rotated-storey.ifc',import.meta.url),'utf8');
 const records="#200=IFCCARTESIANPOINT((0.,0.,5000.));\n#201=IFCAXIS2PLACEMENT3D(#200,$,$);\n#202=IFCLOCALPLACEMENT(#9,#201);\n#203=IFCBUILDINGSTOREY('0QQQQQQQQQQQQQQQQQQQQQ',$,'Second storey',$,$,#202,$,.ELEMENT.,$);\n#204=IFCRELAGGREGATES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,#13,(#203));\n";
 const mm=source.replace('#5=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);','#5=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);').replace(/ENDSEC;\s*END-ISO-10303-21;/,records+'ENDSEC;\nEND-ISO-10303-21;');expect(mm).not.toBe(source);
 const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),{parseIfc4x3Step,ifcNumber}=await import(resolve(root,'🚪️io/step.ts')),{ifcAttributeDeclarations}=await import(resolve(root,'🧬️schema/📚️catalog/🟦️.ts'));
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{const page=await browser.newPage({acceptDownloads:true});const save=async()=>{const [f]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);return readFile(await f.path());};await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#file').setInputFiles({name:'millimetres.ifc',mimeType:'application/x-ifc',buffer:Buffer.from(mm)});await page.locator('#entity option[value="21"]').waitFor({state:'attached'});const panel=page.locator('#wall-authoring');await panel.locator('summary').click();await page.locator('#prism-kind').selectOption('round-column');await page.locator('#prism-storey').selectOption('203');await page.getByLabel('Radius (m)',{exact:true}).fill('0.2');await page.locator('#wall-height').fill('3');await page.locator('#wall-x').fill('1');await page.locator('#wall-y').fill('2');await page.locator('#wall-create').click();await page.waitForFunction(()=>!(document.querySelector('#undo') as HTMLButtonElement).disabled);const output=await save(),snapshot=await parseIfc4x3Step(output.toString()),product=snapshot.entities.find(x=>x.name==='IFCCOLUMN')!,profile=snapshot.entities.find(x=>x.name==='IFCCIRCLEPROFILEDEF')!;
 const get=(row:any,key:string)=>row.args[ifcAttributeDeclarations(row.name)!.findIndex(x=>x.name===key)],find=(id:bigint)=>snapshot.entities.find(x=>x.id===id)!;
 const shape=find(get(product,'Representation').value),body=find(get(shape,'Representations').value[0].value),solid=find(get(body,'Items').value[0].value),placement=find(get(product,'ObjectPlacement').value),axis=find(get(placement,'RelativePlacement').value),point=find(get(axis,'Location').value),containment=snapshot.entities.find(x=>x.name==='IFCRELCONTAINEDINSPATIALSTRUCTURE'&&get(x,'RelatingStructure')?.value===203n)!;
 expect(ifcNumber(get(profile,'Radius'))).toBe(200);expect(ifcNumber(get(solid,'Depth'))).toBe(3000);expect(get(placement,'PlacementRelTo').value).toBe(202n);expect(get(point,'Coordinates').value.map(ifcNumber)).toEqual([1000,2000,0]);expect(get(containment,'RelatedElements').value.some((x:any)=>x.kind==='reference'&&x.value===product.id)).toBe(true);expect(await page.locator('#entity').inputValue()).toBe(String(product.id));
 await page.locator('#inspect-geometry').click();const radius=page.getByLabel('Radius (model units)',{exact:true});await radius.waitFor({state:'visible'});expect(await radius.inputValue()).toBe('200');await page.locator('#undo').click();await page.waitForFunction(()=>!(document.querySelector('#redo') as HTMLButtonElement).disabled);expect((await save()).toString()).toBe(mm);await page.locator('#redo').click();await page.waitForFunction(()=>(document.querySelector('#redo') as HTMLButtonElement).disabled);expect(await save()).toEqual(output);
 }finally{await browser.close();await closeStaticSite(server);}
},60000);

test('round and rectangular column drafts stay separate across locale and kind switches',async()=>{
 const {server,origin}=await serveStaticSite(resolve(directory)),browser=await chromium.launch();
 try{const page=await browser.newPage();await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#new-edition').selectOption('IFC4X3_ADD2');await page.locator('#new-document').click();await page.locator('#wall-authoring summary').click();const kind=page.locator('#prism-kind'),width=page.locator('#wall-length'),depth=page.locator('#wall-thickness');
 await kind.selectOption('column');await width.fill('0.45');await depth.fill('0.65');await kind.selectOption('round-column');expect(await page.getByLabel('Radius (m)',{exact:true}).inputValue()).toBe('0.2');expect(await depth.isDisabled()).toBe(true);expect(await depth.isHidden()).toBe(true);await width.fill('0.3');await page.locator('#language').selectOption('de');expect(await page.getByLabel('Radius (m)',{exact:true}).inputValue()).toBe('0.3');expect(await kind.locator('option:checked').textContent()).toBe('Runde Stütze');await kind.selectOption('column');expect(await width.inputValue()).toBe('0.45');expect(await depth.inputValue()).toBe('0.65');expect(await depth.isEnabled()).toBe(true);expect(await depth.isVisible()).toBe(true);await kind.selectOption('round-column');expect(await width.inputValue()).toBe('0.3');
 }finally{await browser.close();await closeStaticSite(server);}
},60000);
