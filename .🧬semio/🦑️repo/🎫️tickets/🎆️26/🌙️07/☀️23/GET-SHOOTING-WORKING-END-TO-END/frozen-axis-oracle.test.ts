import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
const lines=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/frozen-axis-fixtures.tsv","utf8").trim().split("\n");
test("frozen axis fixture ranges agree with independent SQL arithmetic",()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select 0 a,min(?1,?2) b,max(min(?3,?1),min(?1,?2)) c,max(min(?3+?4,?1),max(min(?3,?1),min(?1,?2))) d");
 expect(lines.length).toBeGreaterThan(0);
 for(const line of lines){
  const [name,...values]=line.split("\t"),[total,frozen,offset,length,...expected]=values.map(Number);
  expect(values).toHaveLength(8);
  const row=oracle.get(total,frozen,offset,length) as {a:number;b:number;c:number;d:number};
  expect([row.a,row.b,row.c,row.d],name).toEqual(expected);
 }
});
