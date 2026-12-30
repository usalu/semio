import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createRequire } from "node:module";
const require=createRequire(resolve("build.mjs"));
const {getDocument}=await import(require.resolve("pdfjs-dist/legacy/build/pdf.mjs"));
const {decode,encode}=await import(resolve("exchange.ts"));
const {invitations}=await import(resolve("model.ts"));
const {gaebOrders,gaebAlternatives}=await import(resolve("formats/xml.ts"));
const {produceOrderPages}=await import(resolve("order-publication.ts"));
const {enclosedOrders}=await import(resolve("order-source.ts"));
const fixture=JSON.parse(await readFile(resolve("../../../🌎️hub/🧩️compositions/📑️tender/🧪️tests/gaeb-native.json")));
const cases=[...fixture.profiles.map(({extension})=>"edited"+extension),"edited.sia.zip","authored.tendering","submit.e1s","submit.crbx"];
let count=0;
for(const name of cases){
  const source=new Uint8Array(await readFile(new URL("./🗑️generated/"+name,import.meta.url)));
  const [doc]=await decode(source,name);
  const header=gaebOrders.get(doc)??gaebAlternatives.get(doc);
  assert.equal(!!header,/\.x8[567]$/.test(name));
  assert.equal(invitations.has(doc),name==="edited.x83");
  for(const de of [true,false])for(const format of ["pdf","layout"]){
    const data=header?(await produceOrderPages(doc,source,format,de)).output:await encode(doc,format,de);
    const bytes=typeof data==="string"?new TextEncoder().encode(data):data;
    const [opened]=await decode(bytes,format==="pdf"?"published.pdf":"published.layout.json");
    assert.deepEqual(opened,doc,name);
    assert.equal(invitations.has(opened),invitations.has(doc));
    if(header){
      assert.deepEqual(gaebOrders.get(opened)??gaebAlternatives.get(opened),header);
      const original=enclosedOrders.get(opened);
      assert.deepEqual(new Uint8Array(await original.arrayBuffer()),source);
    }
    if(format==="pdf"){
      const task=getDocument({data:bytes.slice(),useSystemFonts:true});
      try{
        const pdf=await task.promise;
        const text=(await (await pdf.getPage(1)).getTextContent()).items.map(row=>row.str).join(" ");
        assert.ok(text.length>20);
        const files=await pdf.getAttachments();
        assert.ok(Object.keys(files).length);
        if(header)assert.ok(Object.values(files).some(file=>Buffer.from(file.content).equals(source)));
      }finally{await task.destroy()}
    }
    count++;
  }
  console.log("Published and reopened in both languages",name);
}
console.log("Verified",count,"native publications");

