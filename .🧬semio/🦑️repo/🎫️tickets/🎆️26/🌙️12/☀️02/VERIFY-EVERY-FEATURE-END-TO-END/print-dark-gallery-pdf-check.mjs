import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {fileURLToPath} from "node:url";
const root=new URL("../../../../../../../",import.meta.url);
const require=createRequire(new URL("🧰️framework/🛍️products/📓️print/📦️artifacts/📖️pdf/📜️script.ts",root));
const pdfjs=await import(require.resolve("pdfjs-dist/legacy/build/pdf.mjs"));
const dir=new URL("./🗑️generated/print-viz-39-dark/",import.meta.url);
const collect=async(name)=>{
 const data=new Uint8Array(await Bun.file(new URL(name,dir)).arrayBuffer());
 const pdf=await pdfjs.getDocument({data}).promise;
 try{
  const pages=[];
  for(let n=1;n<=pdf.numPages;n++){
   const page=await pdf.getPage(n),text=await page.getTextContent();
   pages.push({width:page.getViewport({scale:1}).width,height:page.getViewport({scale:1}).height,text:text.items.map(x=>x.str??"").join(" ")});
  }
  return pages;
 }finally{await pdf.destroy();}
};
const before=await collect("viz-39-dark.pdf"),after=await collect("viz-39-dark-compact.pdf");
assert.equal(before.length,4);
assert.deepEqual(after,before);
assert.ok(before[0].text.length>20);
assert.ok(before[1].text.length>20);
console.log(JSON.stringify({pages:before.length,textCharacters:before.map(p=>p.text.length),dimensions:before.map(({width,height})=>[width,height])}));
