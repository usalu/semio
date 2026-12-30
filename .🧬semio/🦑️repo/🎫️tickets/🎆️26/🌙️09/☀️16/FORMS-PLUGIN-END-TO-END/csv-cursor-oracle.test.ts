import {expect,test} from "bun:test";
import {csvParseRows} from "d3-dsv";
import {readFileSync} from "node:fs";

const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🧫️fixtures/cursor.json";
const fixture=JSON.parse(readFileSync(file,"utf8")) as {grants:number[];cases:{id:string;text:string;rows:string[][];oracle:boolean}[]};

test("shared CSV cursor vectors match the independent CSV reader at byte splits",()=>{
 for(const row of fixture.cases.filter(row=>row.oracle)){
  const bytes=new TextEncoder().encode(row.text);
  for(const grant of fixture.grants){
   const decoder=new TextDecoder(),parts:string[]=[];
   for(let at=0;at<bytes.length;at+=grant)parts.push(decoder.decode(bytes.subarray(at,at+grant),{stream:true}));
   parts.push(decoder.decode());
   expect(csvParseRows(parts.join("")),row.id+" grant "+grant).toEqual(row.rows);
  }
 }
});
