/** 🦊 Verifies exact signed mapped pixels and native edit history in stock Firefox. */
import assert from "node:assert/strict";
import {writeFile} from "node:fs/promises";
import {join} from "node:path";
import {makeSignedMappedTextureFixture} from "./ifc-texture-signed-mapped-fixture.ts";
import cases from "./ifc-texture-signed-cases.json";
import image from "./ifc-texture-preview.json";
import {captureExactIfc} from "./ifc-firefox-native-download.mjs";

export async function checkSignedMapped(c){
 const {context,command,evaluate,until,set,click,run}=c;
 await command("browsingContext.setViewport",{context,viewport:{width:1280,height:900},devicePixelRatio:1});
 const axis=[-.75,-.25,.25,.75],coordinates=axis.flatMap(y=>axis.map(x=>[x,y+.11]));
 const pixels=async fit=>{
  await until('document.querySelector("#status")?.textContent?.includes("Pixel texture")');
  await evaluate("new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(true))))");
  const script=`(()=>{const canvas=document.querySelector("#view"),context=canvas.getContext("2d"),base=Math.min(canvas.width,canvas.height)*.35,c=Math.cos(.7),s=Math.sin(.7),pitch=Math.sin(.5),extent=2*(c+s)*base,scale=base*(${fit}?Math.min(canvas.width*.8/extent,canvas.height*.8/(extent*pitch)):1);return JSON.stringify(${JSON.stringify(coordinates)}.map(([x,y])=>Array.from(context.getImageData(Math.round(canvas.width/2+(c*x-s*y)*scale),Math.round(canvas.height/2+pitch*(s*x+c*y)*scale),1,1).data)))})()`;
  return JSON.parse(await evaluate(script));
 };
 for(const [index,vector] of cases.cases.slice(0,2).entries()){
  const source=await makeSignedMappedTextureFixture(vector),buffer=Buffer.from(source),file=join(run,"signed-mapped-"+index+".ifc");
  await writeFile(file,buffer);
  const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
  assert.equal(nodes.length,1);
  await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
  await until('document.querySelector("#document-filename")?.textContent?.includes('+JSON.stringify("signed-mapped-"+index+".ifc")+')');
  await until('!!document.querySelector(\'#entity option[value="1001"]\')');
  await set("entity","1001");
  await until('document.querySelector("#name")?.value === "Textured panel"');
  const [lower,right,top]=vector.coordinates;
  const tile=(a,b,p)=>{const uv=(a+(p+1)*(b-a)/2)*(vector.scale??1);return Math.floor((uv-Math.floor(uv))*2);};
  const expected=coordinates.map(([x,y])=>image.expectedPixels[tile(lower[0],right[0],x)+2*tile(lower[1],top[1],y)].rgba);
  assert.deepEqual(await pixels(false),expected,"occurrence pixels");
  assert.equal(await evaluate('document.querySelector("#undo").disabled'),true);
  const replacement="Mapped panel "+index;
  await set("name",replacement);await click("apply");
  await until('!document.querySelector("#undo").disabled && !document.querySelector("#export").disabled');
  await captureExactIfc({...c,input:Buffer.from(source.replace("'Textured panel'","'"+replacement+"'"))});
  await click("undo");
  await until('document.querySelector("#undo").disabled && !document.querySelector("#redo").disabled');
  await captureExactIfc({...c,input:buffer});
  await set("entity","43");await click("type-preview");
  assert.deepEqual(await pixels(true),expected,"type pixels");
  await captureExactIfc({...c,input:buffer});
 }
 return {cases:2,occurrenceSamples:32,typeSamples:32,exactDownloads:6};
}
