import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createRequire } from "node:module";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
const require=createRequire(resolve("build.mjs"));
const {getDocument}=await import(require.resolve("pdfjs-dist/legacy/build/pdf.mjs"));
const {unzipSync}=require("fflate");
const root=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
for(const locale of ["en-US","de-CH"]){
  const path=ext=>resolve(root,"confirm-browser",locale+"-"+ext);
  for(const name of [".x87","standard.x87"])execFileSync("xmllint",["--nonet","--noout","--schema",resolve(root,"GAEB_DA_XML_87_3.4_2026-09.xsd"),path(name)]);
  const xml=await readFile(path(".x87"));
  const archive=unzipSync(await readFile(path(".tender.zip")));
  const name=JSON.parse(new TextDecoder().decode(archive["manifest.json"])).original;
  assert.equal(name,"ZH-26_154.x87");
  assert.ok(xml.equals(archive["original.bin"]));
  const layout=JSON.parse(await readFile(path(".layout.json")));
  const attachment=layout.dataFields.entries.find(row=>row.questionId==="s.tender.layout.order-source");
  assert.ok(xml.equals(Buffer.from(JSON.parse(attachment.value.value).base64,"base64")));
  const task=getDocument({data:new Uint8Array(await readFile(path(".pdf"))),useSystemFonts:true});
  try {
    const pdf=await task.promise;
    const files=await pdf.getAttachments();
    assert.ok(xml.equals(files[name].content));
    const text=(await (await pdf.getPage(1)).getTextContent()).items.map(v=>v.str).join(" ");
    assert.match(text,locale==="en-US"?/ORDER CONFIRMATION/:/AUFTRAGSBESTÄTIGUNG/);
    assert.match(text,/X87/);
    assert.doesNotMatch(text,/X86/);
    console.log("Verified X87 XML, ZIP, Layout and PDF",locale);
  } finally {await task.destroy()}
}
