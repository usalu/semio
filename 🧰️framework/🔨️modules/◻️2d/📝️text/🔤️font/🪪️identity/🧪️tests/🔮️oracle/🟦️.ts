/** 🪪️ Font identities of shipped files and the refusal of hostile ones, checked against an independent font parser. */
import {expect,test} from "bun:test";
import opentype from "opentype.js";
import law from "./🧫️fixtures/🔣️.json";
import {fontIdentity} from "../../🟦️.ts";

const framework=new URL("../../../../../../../",import.meta.url);

test("shipped font files state the identity an independent parser reads",async()=>{
  for(const {file,...expected} of law.faces){
    const bytes=new Uint8Array(await Bun.file(new URL(file,framework)).arrayBuffer()),independent=opentype.parse(bytes.slice().buffer as ArrayBuffer);
    expect(fontIdentity(bytes),file).toEqual(expected as ReturnType<typeof fontIdentity>);
    expect(independent.numGlyphs,file).toBe(expected.glyphs);
    expect(independent.tables.os2!.usWeightClass,file).toBe(expected.weight);
  }
});
test("files out of bounds are refused with a stable code",()=>{
  for(const row of law.refused)expect(()=>fontIdentity(new Uint8Array(row.bytes)),row.name).toThrow(row.code);
});
