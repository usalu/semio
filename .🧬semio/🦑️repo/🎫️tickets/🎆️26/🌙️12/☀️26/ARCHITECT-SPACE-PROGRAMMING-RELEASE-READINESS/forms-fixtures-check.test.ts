import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✍️answering/🧪️tests/🧫️fixtures");
test("choice and matrix fixture arithmetic has independent SQLite parity",()=>{
 const choice=JSON.parse(readFileSync(resolve(root,"🔣️choice-search.json"),"utf8")); const matrix=JSON.parse(readFileSync(resolve(root,"🔣️matrix-columns.json"),"utf8")); const db=new Database(":memory:");
 try {
  expect(choice.optionCount).toBe(40); expect(choice.selectedCount).toBe(30);
  const page=db.query("SELECT CAST(? / ? AS INTEGER) * ? + 1 AS first, min((CAST(? / ? AS INTEGER) + 1) * ?, ?) AS last");
  for(const row of choice.pages){ const x=page.get(row.offset,16,16,row.offset,16,16,choice.optionCount) as {first:number,last:number};expect(x).toEqual({first:row.first,last:row.last});expect(row.earlier).toBe(x.first>1);expect(row.later).toBe(x.last<choice.optionCount); }
  for(const row of choice.cases){const x=db.query("SELECT instr(lower(printf('Choice %02d.',?)),lower(?)) AS yes, instr(lower(printf('Choice %02d.',?)),lower(?)) AS no").get(row.visible,row.filter,row.hidden,row.filter) as {yes:number,no:number};expect(x.yes).toBeGreaterThan(0);expect(x.no).toBe(0);}
  for(const row of matrix.cases){const x=page.get(row.offset,29,29,row.offset,29,29,matrix.columnCount) as {first:number,last:number};expect(x).toEqual({first:row.first,last:row.last});expect(row.chosen<x.first||row.chosen>x.last).toBe(true);expect(row.hidden<x.first||row.hidden>x.last).toBe(true);expect(row.hidden).not.toBe(row.chosen);}
 }finally{db.close();}
});
