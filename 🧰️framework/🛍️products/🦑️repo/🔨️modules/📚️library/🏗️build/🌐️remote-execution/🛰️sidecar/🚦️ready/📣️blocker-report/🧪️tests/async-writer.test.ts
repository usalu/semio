import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readyBlockerWriterV1} from "../🟦️.ts";
import cases from "./async-writer.json" with {type:"json"};

test("claim attribution matches SQLite for exact and component-prefix paths",async()=>{
 const db=new Database(":memory:");
 try{
  const query=db.query("SELECT json_extract(value,'$.origin') AS origin FROM json_each(?1) WHERE ?2=json_extract(value,'$.path') OR substr(?2,1,length(json_extract(value,'$.path'))+1)=json_extract(value,'$.path')||'/' OR substr(json_extract(value,'$.path'),1,length(?2)+1)=?2||'/' ORDER BY CAST(key AS INTEGER) LIMIT 1");
  for(const row of cases){
   const oracle=(query.get(JSON.stringify(row.claims),row.file) as {origin:string}|null)?.origin??null;
   const actual=await readyBlockerWriterV1("unused",row.file,{read:async()=>row.claims});
   expect(oracle,row.name).toBe(row.expected);expect(actual??null,row.name).toBe(oracle);
  }
 }finally{db.close();}
});

test("a slow claim read leaves the event loop responsive and cancellation returns",async()=>{
 const controller=new AbortController(),reason=Error("cancelled"),never=new Promise<never>(()=>{});
 const pending=readyBlockerWriterV1("unused","a",{signal:controller.signal,read:()=>never});
 const tick=await Promise.race([new Promise<string>(resolve=>setTimeout(()=>resolve("tick"),0)),pending.then(()=>"settled")]);
 expect(tick).toBe("tick");controller.abort(reason);await expect(pending).rejects.toBe(reason);
});

test("an abort during reader setup preserves the abort reason",async()=>{
 const controller=new AbortController(),reason=Error("cancelled");
 await expect(readyBlockerWriterV1("unused","a",{signal:controller.signal,read:()=>{controller.abort(reason);return Promise.reject(Error("late read failure"));}})).rejects.toBe(reason);
});
