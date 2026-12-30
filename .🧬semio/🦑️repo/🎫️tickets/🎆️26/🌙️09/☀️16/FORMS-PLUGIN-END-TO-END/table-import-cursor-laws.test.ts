import {expect,test} from "bun:test";
import {csvParseRows,tsvParseRows} from "d3-dsv";
import {readFileSync} from "node:fs";

const root="✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any";
const fixture=JSON.parse(readFileSync(root+"/🚪️io/📊️tables/🧪️tests/🧫️fixtures/table-import-cursor.json","utf8")) as {chunkBytes:number[];cases:{id:string;format:"csv"|"tsv";text:string;rows:string[][];thirdParty:boolean}[]};

test("table grammar vectors survive each byte boundary and match d3 where grammars coincide",()=>{
 for(const row of fixture.cases){
  const source=new TextEncoder().encode(row.text);
  for(const width of fixture.chunkBytes){
   const decoder=new TextDecoder(),parts:string[]=[];
   for(let at=0;at<source.length;at+=width)parts.push(decoder.decode(source.subarray(at,at+width),{stream:true}));
   parts.push(decoder.decode());const text=parts.join("").replace(/^\uFEFF/u,"");
   const records=row.thirdParty?(row.format==="csv"?csvParseRows(text):tsvParseRows(text)):(()=>{const sep=text.includes("\r\n")?"\r\n":"\n",body=text.endsWith(sep)?text.slice(0,-sep.length):text;return body?body.split(sep).map(line=>line.split("\t")):[]})();
   expect(records,row.id+" width "+width).toEqual(row.rows);
  }
 }
});

test("one quoted response can exceed a single row-sized work grant",()=>{
 const value="a".repeat(131073),text='responseId,name\r\nr1,"'+value+'"\r\n',records=csvParseRows(text);
 expect(records[1]![1]).toBe(value);
 expect(new TextEncoder().encode(text).length).toBeGreaterThan(2*65536);
});
