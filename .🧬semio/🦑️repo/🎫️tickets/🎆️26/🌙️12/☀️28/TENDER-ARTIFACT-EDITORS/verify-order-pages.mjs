import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";
const {produceOrderPages}=await import(resolve("order-publication.ts"));
const {decode}=await import(resolve("exchange.ts"));
const {enclosedOrders}=await import(resolve("order-source.ts"));
const folder=resolve(process.env.T,"🗑️generated");
const read=async name=>new Uint8Array(await readFile(resolve(folder,name)));
for(const name of ["direct","rich","supplement"]){
  const pdf=await read(name+"-pdf.pdf");
  const layout=await read(name+"-layout.layout.json");
  const original=await read("offline-"+name+".x86");
  const snapshot=JSON.parse(new TextDecoder().decode(layout));
  const field=snapshot.dataFields.entries.find(row=>row.questionId==="s.tender.layout.order-source");
  assert.deepEqual(new Uint8Array(Buffer.from(JSON.parse(field.value.value).base64,"base64")),original);
  const task=getDocument({data:pdf.slice(),useSystemFonts:true});
  try {
    const file=await task.promise;
    const entries=await file.getAttachments();
    const order=Object.values(entries).find(entry=>entry.filename.endsWith(".x86"));
    assert.deepEqual(order.content,original);
    const page=await file.getPage(1);
    const text=(await page.getTextContent()).items.map(span=>span.str).join(" ");
    for(const word of ["Auftragnehmer","München","ZH-26/154"])assert.ok(text.includes(word),word);
  } finally {await task.destroy()}
  for(const [bytes,source,target] of [[pdf,"Order.pdf","layout"],[layout,"Order.layout.json","pdf"]]){
    const [doc]=await decode(bytes,source);
    const xml=new Uint8Array(await enclosedOrders.get(doc).arrayBuffer());
    const {output}=await produceOrderPages(doc,xml,target,false);
    const [other]=await decode(output,target==="pdf"?"Output.pdf":"Output.layout.json");
    assert.deepEqual(other,doc);
    assert.deepEqual(new Uint8Array(await enclosedOrders.get(other).arrayBuffer()),original);
  }
  console.log("Verified cross-publication",name);
}
const xml=await read("large.x86");
const [doc]=await decode(xml,"original.x86");
for(const format of ["pdf","layout"]){
  const begin=performance.now();
  {
    const {output,proof}=await produceOrderPages(doc,xml,format,true);
    const generated=performance.now();
    const [other]=await decode(output,format==="pdf"?"File.pdf":"File.layout.json");
    assert.deepEqual(doc,other);
    assert.deepEqual(new Uint8Array(await enclosedOrders.get(other).arrayBuffer()),xml);
    console.log("10000 positions",format,output.length,proof.length,Math.round(generated-begin),Math.round(performance.now()-generated));
  }
}
