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
  const path=ext=>resolve(root,"ref-browser",locale+"-Alternative"+ext);
  for(const name of [".x85"])execFileSync("xmllint",["--nonet","--noout","--schema",resolve(root,"GAEB_DA_XML_85_3.4_2026-09.xsd"),path(name)]);
  const xml=await readFile(path(".x85"));
  assert.match(xml.toString(),/<Country>Switzerland<\/Country>/);
  const archive=unzipSync(await readFile(path(".tender.zip")));
  const name=JSON.parse(new TextDecoder().decode(archive["manifest.json"])).original;
  assert.equal(name,"Alternative.x85.zip");
  const pair=await readFile(path(".x85.zip"));
  const contents=unzipSync(pair);
  const manifest=JSON.parse(Buffer.from(contents["manifest.json"]));
  assert.ok(xml.equals(contents["Alternative.x85"]));
  const reference=resolve(root,"ref-browser",locale+"-reference.x83");
  validate83(reference);
  assert.ok((await readFile(reference)).equals(contents["Invitation.x83"]));
  for(const key of ["Alternative.x85","Invitation.x83"])assert.equal(createHash("sha256").update(contents[key]).digest("hex"),manifest[key]);
  assert.ok(pair.equals(archive["original.bin"]));
  const layout=JSON.parse(await readFile(path(".layout.json")));
  const attachment=layout.dataFields.entries.find(row=>row.questionId==="s.tender.layout.order-source");
  assert.ok(pair.equals(Buffer.from(JSON.parse(attachment.value.value).base64,"base64")));
  const task=getDocument({data:new Uint8Array(await readFile(path(".pdf"))),useSystemFonts:true});
  try {
    const pdf=await task.promise;
    const files=await pdf.getAttachments();
    assert.ok(pair.equals(files[name].content));
    const text=(await (await pdf.getPage(1)).getTextContent()).items.map(v=>v.str).join(" ");
    assert.match(text,locale==="en-US"?/ALTERNATIVE BID/:/NEBENANGEBOT/);
    assert.match(text,/X85/);
    assert.match(text,/Switzerland/);
    assert.match(text,/Bidder North/);
    assert.doesNotMatch(text,/X86/);
    console.log("Verified X85 XML, ZIP, Layout and PDF",locale);
  } finally {await task.destroy()}
}


import {createHash} from "node:crypto";
function validate83(path){execFileSync("xmllint",["--nonet","--noout","--schema",resolve(root,"GAEB_DA_XML_83_3.4_2026-09.xsd"),path])}
validate83(resolve(root,"reference.x83"));
execFileSync("xmllint",["--nonet","--noout","--schema",resolve(root,"GAEB_DA_XML_85_3.4_2026-09.xsd"),resolve(root,"proposal.x85")]);
const {resolvePair,readPair}=await import(resolve("formats/alternative-package.ts"));
const original=await readFile(resolve(root,"reference.x83")),bid=await readFile(resolve(root,"proposal.x85"));
const resolved=await resolvePair(new File([original],"reference.x83"),bid);
assert.ok(resolved.editable);
assert.ok(resolved.source.changes.some(v=>v.status==="Modified"));
assert.deepEqual(readPair(resolved.bytes).doc,resolved.doc);
console.log("Verified native proposal with browser decoder");
