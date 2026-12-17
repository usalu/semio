import { expect,test } from "bun:test";
import { Buffer } from "node:buffer";
import law from "./archive-export-roster-contract.json";

const workspace=new URL("../../../../../../../",import.meta.url);
const { decodeArchiveExportRoster, encodeArchiveExportRoster }=await import(new URL(
  "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/📤️export-roster/🟦️.ts",workspace).href);

test("archive export roster agrees with the independent binary layout and preserves ordered roots",()=>{
  const carrier=Buffer.alloc(law.headerBytes+law.entryBytes*law.roots.length);
  carrier.write(law.magic,0);
  carrier.writeUInt16BE(law.roots.length,4);
  law.roots.forEach((root,index)=>{
    const at=law.headerBytes+law.entryBytes*index;
    Buffer.from(root.root,"hex").copy(carrier,at);
    carrier.writeUInt32BE(root.size,at+32);
    carrier.writeUInt16BE(root.pages,at+36);
  });
  const expected=law.roots.map(root=>({version:law.version,...root}));
  expect(Buffer.from(encodeArchiveExportRoster(expected)).equals(carrier)).toBe(true);
  expect(decodeArchiveExportRoster(carrier)).toEqual(expected);
  for(const name of law.invalid){
    let wire=Buffer.from(carrier);
    if(name==="magic") wire[0]^=255;
    if(name==="truncated") wire=wire.subarray(0,-1);
    if(name==="padded") wire=Buffer.concat([wire,Buffer.from([0])]);
    if(name==="duplicate") wire.copy(wire,law.headerBytes+law.entryBytes,law.headerBytes,law.headerBytes+32);
    if(name==="page-count") wire.writeUInt16BE(3,law.headerBytes+36);
    if(name==="too-many") wire.writeUInt16BE(law.maxRoots+1,4);
    expect(()=>decodeArchiveExportRoster(wire),name).toThrow();
  }
});
