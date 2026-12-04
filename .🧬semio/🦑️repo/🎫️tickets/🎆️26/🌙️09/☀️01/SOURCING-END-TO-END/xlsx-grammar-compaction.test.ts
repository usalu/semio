import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
const relative="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🚪️io/📝️text/🧬️mutations/📖️.grammar.semio";
test("restored grammar matches every line of the frozen source",()=>{
 const before=readFileSync(join(".cache/s/18696fc91be9",relative),"utf8"),after=readFileSync(relative,"utf8"),lines=(text:string)=>text.split("\n").filter(line=>line.trim()!==""&&!line.trimStart().startsWith("#"));
 expect(lines(after)).toEqual(lines(before));
 const db=new Database(":memory:");
 try {
  const oracle=db.query("select json_group_array(value) lines from json_each(?1) where trim(value)<>'' and substr(ltrim(value),1,1)<>'#'");
  expect(oracle.get(JSON.stringify(after.split("\n")))).toEqual(oracle.get(JSON.stringify(before.split("\n"))));
 }finally{db.close();}
 expect(after).toBe(before);
});
