import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createPackedRowStoreV1,createPackedRowListBuilderV1,packRowListV1} from "../../🟨️.mjs";
import rows from "./🔣️.json" with {type:"json"};

test("streamed rows have the same order, identities and indexed lookup as the array path and SQLite",()=>{
 const store=createPackedRowStoreV1(),builder=createPackedRowListBuilderV1(store),sql=new Database(":memory:");
 try{
  sql.run("create table rows (ordinal integer, kind text, path text, fact text)");
  for(let i=0;i<rows.length;i++){const row=rows[i]!;builder.push(row.kind,row.path,row.fact);sql.run("insert into rows values (?,?,?,?)",[i,row.kind,row.path,JSON.stringify(row.fact)]);}
  const list=builder.finish(),array=packRowListV1(store,rows)!;
  const oracle=sql.query("select kind,path,json(fact) fact from rows order by ordinal").all() as {kind:string;path:string;fact:string}[];
  expect(list.rows()).toEqual(oracle.map(row=>({...row,fact:JSON.parse(row.fact)})));expect([...list.ids]).toEqual([...array.ids]);
  expect(list.at(0)).toEqual(rows[0]);expect(list.at(2)).toBe(list.at(0));expect(list.at(3)).toBeUndefined();expect(list.some((kind,path)=>kind==="file"&&path==="/b")).toBe(true);
 }finally{sql.close();}
});
