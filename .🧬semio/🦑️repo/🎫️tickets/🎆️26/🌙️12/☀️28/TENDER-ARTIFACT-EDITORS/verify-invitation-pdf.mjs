import {readFile} from "node:fs/promises";
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {createRequire} from "node:module";
const {getDocument}=await import(createRequire(resolve("build.mjs")).resolve("pdfjs-dist/legacy/build/pdf.mjs"));
const {prepareExport}=await import(resolve("inspection.ts"));
const {decode}=await import(resolve("exchange.ts"));
const {invitations}=await import(resolve("model.ts"));
const {document}=JSON.parse(await readFile(resolve("🧪️tests/cases.json")));
for(const de of [true,false]) for(const format of ["layout","xlsx","csv","sia"]){
  const copy=await prepareExport(document,"pdf",de,false,undefined,false,format,true);
  const task=getDocument({data:copy.data,useSystemFonts:true});
  try {
    const pdf=await task.promise;
    const files=await pdf.getAttachments();
    const name=copy.enclosed.name;
    const [doc,kind]=await decode(files[name].content,name);
    assert.equal(kind,format);
    assert(invitations.has(doc));
    assert.deepEqual({...doc,unpriced:true},JSON.parse(new TextDecoder().decode(files["tendering.json"].content)));
    const text=(await (await pdf.getPage(1)).getTextContent()).items.map(v=>v.str).join(" ");
    assert.match(text,/AUSSCHREIBUNG|INVITATION/);
    assert.doesNotMatch(text,/×|MwSt|VAT|Subtotal|Netto/i);
    console.log("PDF.js checked",name,de);
  } finally {await task.destroy()}
}
