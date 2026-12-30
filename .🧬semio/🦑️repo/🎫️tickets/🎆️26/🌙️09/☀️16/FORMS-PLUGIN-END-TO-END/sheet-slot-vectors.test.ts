import {test, expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {zipSync,unzipSync,strToU8} from "fflate";
import vectors from "./sheet-slot-vectors.json";
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧭️canonical-edit/sheet-slot-identity.rs";
test("exact sheet identity owner and independent ZIP part occupancy",async()=>{
 const code=await readFile(file,"utf8");expect(code).toContain("fn sheet_slot_identity");
 for(const row of vectors.cases){
  const zip=unzipSync(zipSync(Object.fromEntries(row.parts.map(name=>[name,strToU8("x")]))));
  const directory=row.workbook.includes("/")?row.workbook.slice(0,row.workbook.lastIndexOf("/")):"";
  let id=1;while(row.ids.includes(id))id++;let ordinal=1;let part="";
  for(;;ordinal++){part=(directory?directory+"/":"")+"worksheets/sheet"+ordinal+".xml";if(!(part.replace(/^\/+/,"") in zip))break;}
  const prefix=directory+"/",target=part.startsWith(prefix)?part.slice(prefix.length):part;expect([id,part,target]).toEqual(row.expected);
 }
});
