import {expect,test} from 'bun:test';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {chromium,type Page} from 'playwright';
import {inspectStandaloneIfcPages} from './ifc-standalone-inventory.ts';
const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,'🗑️generated/ifc-frame-error-a')),pin=process.env.IFC_POC_TEST_MANIFEST;
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts')).href);
async function manyWalls(){const source=await readFile(resolve(directory,'wall.ifc'),'utf8'),rows:string[]=[];for(let i=0;i<1400;i++){const guid='0'+i.toString(36).padStart(21,'0');rows.push(`#${1000+i}=IFCWALL('${guid}',$,'Repeated wall',$,$,#9,#15,$,.NOTDEFINED.);`)}const tail=source.lastIndexOf('ENDSEC;');return Buffer.from(source.slice(0,tail)+rows.join('\n')+'\n'+source.slice(tail));}
const setup=async(page:Page)=>page.addInitScript(()=>{(window as any).__paintFault='';(window as any).__paintFaults=0;const fill=CanvasRenderingContext2D.prototype.fill;CanvasRenderingContext2D.prototype.fill=function(...args:any[]){const mode=(window as any).__paintFault;if(mode&&(mode==='progressive'?this.canvas.id!=='view':this.canvas.id==='view')){(window as any).__paintFault='';(window as any).__paintFaults++;if(mode==='progressive')(document.querySelector('#frame-stop') as HTMLButtonElement)?.focus();throw Error('test-one-time-paint-fault')}return Reflect.apply(fill,this,args)}});
test('progressive paint failure recovers visibly without losing the native model',async()=>{
 if(!pin)throw Error('Provide inventory pin');expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true}),errors:string[]=[];page.on('pageerror',e=>errors.push(e.message));
 try{await setup(page);await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});const source=await manyWalls();await page.evaluate(()=>{(window as any).__paintFault='progressive'});await page.locator('#file').setInputFiles({name:'large.ifc',mimeType:'application/x-ifc',buffer:source});await page.waitForFunction(()=>(window as any).__paintFaults===1,undefined,{timeout:90000});await page.locator('#preview-frame-error').waitFor({state:'visible',timeout:5000});expect(await page.locator('#preview-frame-error').textContent()).toContain('Preview could not be drawn');expect(await page.locator('#frame-progress').isHidden()).toBe(true);expect(await page.locator('#download-preview').isDisabled()).toBe(true);expect(await page.evaluate(()=>document.activeElement?.id)).toBe('view');const [file]=await Promise.all([page.waitForEvent('download'),page.locator('#export').click()]);expect(await readFile((await file.path())!)).toEqual(source);expect(errors).toEqual([]);
  await page.locator('#fit').click();await page.locator('#preview-frame-error').waitFor({state:'hidden',timeout:90000});await page.waitForFunction(()=>!(document.querySelector('#download-preview') as HTMLButtonElement).disabled);expect(await page.locator('#frame-progress').isHidden()).toBe(true);
  await page.locator('#language').selectOption('de');await page.locator('#frame-progress').waitFor({state:'hidden',timeout:90000});await page.evaluate(()=>{(window as any).__paintFault='progressive'});await page.locator('#plus').click();await page.waitForFunction(()=>(window as any).__paintFaults===2,undefined,{timeout:90000});await page.locator('#preview-frame-error').waitFor({state:'visible',timeout:5000});expect(await page.locator('#preview-frame-error').textContent()).toContain('Vorschau konnte nicht gezeichnet werden');expect(await page.locator('#download-preview').isDisabled()).toBe(true);expect(await page.locator('#frame-progress').isHidden()).toBe(true);await page.locator('#fit').click();await page.locator('#preview-frame-error').waitFor({state:'hidden',timeout:90000});await page.waitForFunction(()=>!(document.querySelector('#download-preview') as HTMLButtonElement).disabled);expect(errors).toEqual([]);
 }finally{await browser.close();await closeStaticSite(server)}expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
},180000);
test('synchronous repaint failure never authorizes partially painted PNG or picking',async()=>{
 if(!pin)throw Error('Provide inventory pin');const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch(),page=await browser.newPage({acceptDownloads:true}),errors:string[]=[];page.on('pageerror',e=>errors.push(e.message));
 try{await setup(page);await page.goto(origin);await page.locator('#language').selectOption('en');await page.locator('#editor').waitFor({state:'visible'});await page.locator('#sample').click();await page.waitForFunction(()=>!(document.querySelector('#download-preview') as HTMLButtonElement).disabled);await page.locator('#entity').selectOption('8');await page.evaluate(()=>{(window as any).__paintFault='sync'});await page.locator('#surface-edges').click();await page.waitForFunction(()=>(window as any).__paintFaults===1);await page.locator('#preview-frame-error').waitFor({state:'visible',timeout:5000});expect(await page.locator('#download-preview').isDisabled()).toBe(true);await page.locator('#view').click({position:{x:100,y:100}});expect(await page.locator('#entity').inputValue()).toBe('8');await page.locator('#fit').click();await page.locator('#preview-frame-error').waitFor({state:'hidden'});await page.waitForFunction(()=>!(document.querySelector('#download-preview') as HTMLButtonElement).disabled);expect(errors).toEqual([]);
 }finally{await browser.close();await closeStaticSite(server)}
},60000);

test("failed final canvas publication keeps the native model and redraws explicitly", async () => {
  if (!pin) throw Error("Provide inventory pin");
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.addInitScript(() => {
      const state = window as Window & { publicationFaults: number };
      state.publicationFaults = 0;
      const drawImage = CanvasRenderingContext2D.prototype.drawImage;
      CanvasRenderingContext2D.prototype.drawImage = function (...args) {
        if (this.canvas.id === "view" && args[0] instanceof HTMLCanvasElement && !state.publicationFaults) {
          state.publicationFaults++;
          throw Error("test-one-time-publication-fault");
        }
        return Reflect.apply(drawImage, this, args);
      };
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const source = await manyWalls();
    await page.locator("#file").setInputFiles({ name: "publication.ifc", mimeType: "application/x-ifc", buffer: source });
    await page.locator("#preview-frame-error").waitFor({ state: "visible" });
    expect(await page.evaluate(() => (window as Window & { publicationFaults: number }).publicationFaults)).toBe(1);
    expect(await page.locator("#frame-controls").isHidden()).toBe(true);
    expect(await page.locator("#download-preview").isDisabled()).toBe(true);
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
    expect(await page.locator("#preview-frame-error").isVisible()).toBe(true);
    await page.locator("#fit").click();
    await page.locator("#preview-frame-error").waitFor({ state: "hidden" });
    await page.waitForFunction(() => !document.querySelector<HTMLButtonElement>("#download-preview")?.disabled);
    expect(errors).toEqual([]);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
