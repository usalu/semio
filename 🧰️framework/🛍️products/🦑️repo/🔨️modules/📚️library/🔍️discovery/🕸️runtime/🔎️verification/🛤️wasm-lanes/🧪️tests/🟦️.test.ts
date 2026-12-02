/** 🛤️ Current Wasm evidence is selected only from its compiler's own lane. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {fileURLToPath} from "node:url";
import {resolve} from "node:path";
import {findCurrentLaneWasmV1} from "../🟦️.ts";
const root=fileURLToPath(new URL("./f",import.meta.url));
test("only current evidence owned by its lane may win",async()=>{
 const db=new Database(":memory:");try{
  const rows=[{id:"valid",time:2,valid:1,owner:1},{id:"newest",time:3,valid:1,owner:1},{id:"wrong-owner",time:9,valid:1,owner:0},{id:"stale",time:10,valid:0,owner:1}];
  db.exec("create table candidates(id text, time integer, valid integer, owner integer)");const put=db.prepare("insert into candidates values (?,?,?,?)");for(const row of rows)put.run(row.id,row.time,row.valid,row.owner);
  const expected=(db.query("select id from candidates where valid=1 and owner=1 order by time desc limit 1").get() as {id:string}).id;
  const chosen=await findCurrentLaneWasmV1(root,async (receipt:any)=>receipt.id==="stale"?undefined:{buildDirectory:resolve(root,"l",receipt.owner)});
  expect(chosen?.receipt.id).toBe(expected);expect(chosen?.receipt.id).toBe("newest");
  expect(await findCurrentLaneWasmV1(root,async()=>undefined)).toBeUndefined();
 }finally{db.close();}
});
