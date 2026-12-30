import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
const require=createRequire(resolve("build.mjs"));
const {getDocument}=await import(require.resolve("pdfjs-dist/legacy/build/pdf.mjs"));
const {decode,encode}=await import(resolve("exchange.ts"));
const fixture=JSON.parse(await readFile("🧪️tests/native-large.json"));
const items=[];
for(let i=1;i<=fixture.sectionCount;i++){
  const group=String(i).padStart(2,"0");
  items.push({...fixture.section,id:"section-"+group,code:group});
  for(let j=1;j<=fixture.positionsPerSection;j++){
    const code=group+"."+String(j).padStart(3,"0");
    items.push({...fixture.position,id:"position-"+code,code});
  }
}
const doc={...fixture.document,items};
const positions=items.filter(item=>item.kind==="item").map(item=>item.code);
for(const [format,ext] of [["gaeb","x82"],["onorm","onlv"],["sia","crbx"],["tendering","tendering"]]){
  const original=await encode(doc,format,false);
  const [opened]=await decode(typeof original==="string"?new TextEncoder().encode(original):original,"case."+ext);
  for(const de of [true,false]){
    const bytes=await encode(opened,"pdf",de);
    const task=getDocument({data:bytes,useSystemFonts:true});
    try{
      const pdf=await task.promise;
      const body=[];
      for(let page=1;page<=pdf.numPages;page++){
        const text=await (await pdf.getPage(page)).getTextContent();
        body.push(text.items.map(item=>item.str).join(" "));
      }
      const text=body.join(" ");
      const codes=text.match(/\b\d{2}\.\d{3}\b/g)??[];
      assert.equal(codes.length,positions.length);
      assert.deepEqual(codes,positions);
      const total=new Intl.NumberFormat(de?"de-DE":"en-GB",{useGrouping:false,minimumFractionDigits:2}).format(fixture.expected.grossCents/100);
      assert.ok(text.includes("CHF "+total),text.slice(-260));
      const quantity=de?"2,5 m² × 140,25 CHF":"2.5 m² × 140.25 CHF";
      assert.equal(text.split(quantity).length-1,positions.length);
      console.log(format,de?"de":"en",pdf.numPages,"pages",codes.length,"ordered quantities and prices",total);
    }finally{await task.destroy()}
  }
}
