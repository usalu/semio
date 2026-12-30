import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { awaitR2PrelandingV1 } from "./r2-prelanding";
import cases from "./r2-prelanding.json";

test("prelanding waits for both paths and settles an aborted sibling",async()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){
  const controller=new AbortController(),started:string[]=[],settled:string[]=[];
  const branch=(name:string,pass:boolean)=>async()=>{started.push(name);try{if(!pass)throw Error(name);if(!row.publish)await new Promise<void>((_,reject)=>controller.signal.addEventListener("abort",()=>reject(Error("aborted")),{once:true}));return name}finally{settled.push(name)}};
  const promise=awaitR2PrelandingV1(controller,branch("native",row.native),branch("managed",row.managed));
  if(row.publish)expect(await promise).toBe("managed");else await expect(promise).rejects.toThrow();
  const oracle=db.query("SELECT ?1 AND ?2 AS publish").get(row.native?1:0,row.managed?1:0) as {publish:number};
  expect(Boolean(oracle.publish)).toBe(row.publish);expect(started.sort()).toEqual(["managed","native"]);expect(settled.sort()).toEqual(["managed","native"]);expect(controller.signal.aborted).toBe(!row.publish);
 }}finally{db.close()}
});
