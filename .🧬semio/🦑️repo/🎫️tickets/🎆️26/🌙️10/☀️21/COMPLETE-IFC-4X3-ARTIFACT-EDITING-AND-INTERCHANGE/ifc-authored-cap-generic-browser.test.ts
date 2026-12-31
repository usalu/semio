/** 🖼️ Exercises generic discovery, truthful fallback and world-frame raster. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {chromium} from "playwright";
import {Matrix4,Vector3} from "three";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";
const candidate=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/cap-generic-b"));
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc");
const source=(await readFile(fixture)).toString();
const rename=(text:string)=>text.replace(/#(\d+)/gu,(_,n)=>"#"+(Number(n)+1000));
const insert=(text:string,rows:string)=>text.replace("\r\nENDSEC;\r\n\r\nEND-ISO-10303-21;","\r\n"+rows+"\r\nENDSEC;\r\n\r\nEND-ISO-10303-21;");
const transformed=insert(source.replace("#184= IFCLOCALPLACEMENT($,#11);","#184= IFCLOCALPLACEMENT($,#185);"),"#185= IFCAXIS2PLACEMENT3D(#186,#187,#8);\r\n#186= IFCCARTESIANPOINT((4.,5.,6.));\r\n#187= IFCDIRECTION((0.,0.6,0.8));");
const styled=insert(source,"#990= IFCSTYLEDITEM(#115,(#991),$);\r\n#991= IFCSURFACESTYLE($,.BOTH.,(#992));\r\n#992= IFCSURFACESTYLESHADING(#993,$);\r\n#993= IFCCOLOURRGB($,0.2,0.4,0.6);");
test("renumbered world face, transformed raster, local fallback and stale selection",async()=>{
 const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
 try{const page=await browser.newPage({viewport:{width:1250,height:950},acceptDownloads:true});page.setDefaultTimeout(15000);const errors:string[]=[];page.on("pageerror",e=>errors.push(String(e)));
 await page.addInitScript(()=>{const state=window as any,native=Blob.prototype.text;state.__holdCap=false;Blob.prototype.text=async function(){if(state.__holdCap){await new Promise<void>(resolve=>{state.__releaseCap=resolve})}return native.call(this)}});
 await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
 const show=page.locator("#advanced-cap-show"),panel=page.locator("#advanced-cap-canvas"),status=page.locator("#advanced-cap-status");
 const open=async(text:string,id:string)=>{await page.locator("#file").setInputFiles({name:"case.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(text)});await page.locator("#entity-search:enabled").fill(id);await page.locator("#entity option[value='"+id+"']").waitFor({state:"attached"});await page.locator("#entity").selectOption(id);await show.waitFor({state:"visible"})};
 const paint=async()=>{await show.click();await panel.waitFor({state:"visible"})};
 await open(rename(source),"1181");await paint();expect(await status.textContent()).toContain("face #1115 in world coordinates");expect(await exactExport(page)).toEqual(Buffer.from(rename(source)));expect(await panel.isVisible()).toBe(true);expect(await status.textContent()).toContain("world coordinates");
 await open(transformed,"181");await paint();expect(await status.textContent()).toContain("world coordinates");
 const box=await panel.evaluate((element:HTMLCanvasElement)=>{const {width,height}=element,data=element.getContext("2d")!.getImageData(0,0,width,height).data;let minX=width,maxX=0,minY=height,maxY=0;for(let y=0;y<height;y++)for(let x=0;x<width;x++)if(data[(y*width+x)*4+3]!>0){minX=Math.min(minX,x);maxX=Math.max(maxX,x);minY=Math.min(minY,y);maxY=Math.max(maxY,y)}return [maxX-minX+1,maxY-minY+1]});
 const matrix=new Matrix4().makeRotationX(-Math.asin(.6));const corners=[[0,0,1],[1,0,1],[1,1,1],[0,1,1]].map(p=>new Vector3(...p as [number,number,number]).applyMatrix4(matrix));const spanX=Math.max(...corners.map(p=>p.x))-Math.min(...corners.map(p=>p.x)),spanY=Math.max(...corners.map(p=>p.y))-Math.min(...corners.map(p=>p.y));expect(Math.abs(box[0]!-200*spanX)).toBeLessThan(6);expect(Math.abs(box[1]!-200*spanY)).toBeLessThan(6);
 await open(styled,"181");await paint();expect(await status.textContent()).toContain("in local coordinates; placement and style unvalidated");expect(await exactExport(page)).toEqual(Buffer.from(styled));
 await open(source,"181");await page.evaluate(()=>{(window as any).__holdCap=true});await show.click();await page.waitForFunction(()=>typeof (window as any).__releaseCap==="function");await page.locator("#entity-search").fill("21");await page.locator('#entity option[value="21"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("21");await page.evaluate(()=>{(window as any).__holdCap=false;(window as any).__releaseCap()});await page.waitForTimeout(100);expect(await panel.isHidden()).toBe(true);expect(errors).toEqual([]);
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
