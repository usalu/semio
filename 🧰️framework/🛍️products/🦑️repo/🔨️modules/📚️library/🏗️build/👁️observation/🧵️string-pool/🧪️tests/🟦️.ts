import {expect,test} from "bun:test";
import cases from "./🔣️.json";
import {createStringPoolV1} from "../🟨️.mjs";

for(const row of cases.cases){
 test("string pool: "+row.name,()=>{
  const pool=createStringPoolV1(row.maximumCharacters);
  for(const text of row.texts)expect(pool.share(text)).toBe(text);
  expect(pool.stats()).toEqual({entries:row.entries,characters:row.characters});
 });
}

test("string pool: equal strings answer the first instance and non-strings pass through",()=>{
 const pool=createStringPoolV1(100),first="ab"+"cd",second=["ab","cd"].join("");
 expect(pool.share(first)).toBe(first);
 expect(pool.share(second)).toBe(first);
 expect(pool.share(7 as never)).toBe(7);
});
