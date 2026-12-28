/** 🧫️ Bold and italic follow the language-neutral law, and the faces it grants each family are those opentype.js reads from the shipped files. */
import {readFileSync} from "node:fs";
import {parse} from "opentype.js";
import {describe,expect,it} from "vitest";
import {planTextStyle,type TextStyleFace,type TextStyleOperation} from "../🟦️.ts";
import law from "./🧫️fixtures/🔣️.json";
const root=new URL("../../../../../../../../../../../../../../",import.meta.url);
const read=(file:string):TextStyleFace=>{const bytes=readFileSync(new URL(encodeURI(file),root)),font=parse(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength));return{weight:font.tables.os2.usWeightClass,italic:(font.tables.os2.fsSelection&1)===1};};
const facesOf=(name:string):readonly TextStyleFace[]=>law.families.find(family=>family.family===name)!.faces;
describe("text style",()=>{
  it("grants a family only the faces its files hold",()=>{for(const family of law.families)for(const face of family.faces)expect(read(face.file),face.file).toEqual({weight:face.weight,italic:face.italic});});
  it("switches bold and italic or refuses",()=>{for(const row of law.cases)expect(planTextStyle(row.texts.map(text=>({id:text.id,weight:text.weight,italic:text.italic,faces:facesOf(text.family)})),row.operation as TextStyleOperation),row.name).toEqual(row.expected);});
});
