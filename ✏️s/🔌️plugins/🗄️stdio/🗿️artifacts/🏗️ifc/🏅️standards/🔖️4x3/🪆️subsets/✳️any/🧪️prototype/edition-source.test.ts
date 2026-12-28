import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { exportEarlierIfcSource } from "./edition-source.ts";
const fixture="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/placed-extrusion.ifc";
test("valid multibyte comments and escaped unicode preserve every other byte",async()=>{
 const source="\uFEFF"+(await readFile(fixture,"utf8")).replace("HEADER;","HEADER; /* café 🏗 */").replace(/\r?\n/g,"\r\n");
 const original=new Blob([source]),decoded=await original.text(),slots=new Map([[17n,new Map([[2,{kind:"string" as const,value:"Müller 🏗"}]])]]);
 const output=await exportEarlierIfcSource(original,decoded,slots,undefined);
 const expected=source.replace("'Placed Wall'",String.raw`'M\X2\00FC\X0\ller \X4\0001F3D7\X0\'`);
 expect(Buffer.from(await output.arrayBuffer())).toEqual(Buffer.from(expected));
});
test("invalid UTF-8 before a changed slot is refused rather than rewritten",async()=>{
 const source=(await readFile(fixture,"utf8")).replace("HEADER;","HEADER; /* invalid-byte */");
 const bytes=Buffer.from(source),at=bytes.indexOf("invalid-byte")+3,original=new Blob([bytes.subarray(0,at),new Uint8Array([255]),bytes.subarray(at)]),decoded=await original.text();
 const slots=new Map([[17n,new Map([[2,{kind:"string" as const,value:"Changed"}]])]]);
 await expect(exportEarlierIfcSource(original,decoded,slots,undefined)).rejects.toThrow();
});
test("unmatched or nontext slots refuse without output",async()=>{
 const text=await readFile(fixture,"utf8"),original=new Blob([text]);
 await expect(exportEarlierIfcSource(original,text,new Map([[9999n,new Map([[2,{kind:"string" as const,value:"Changed"}]])]]),undefined)).rejects.toThrow("edition.source-slots");
 await expect(exportEarlierIfcSource(original,text,new Map([[17n,new Map([[5,{kind:"string" as const,value:"Changed"}]])]]),undefined)).rejects.toThrow("edition.source-slots");
});
