import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./short-overlay-ownership.json" with {type:"json"};
import {cleanRemoteRootsV1,remoteCleanProtectedNameV1} from "../🧼️clean/🟦️.ts";

test("short playground overlay names are protected independently of lease observation",async()=>{
 const db=new Database(":memory:"),removed:string[]=[];
 try {
  for(const row of rows){
   const oracle=(db.query("select length(?)=14 and substr(lower(?),1,2)='o-' and substr(lower(?),3) not glob '*[^0-9a-f]*' as protected").get(row.name,row.name,row.name) as {protected:number}).protected===1;
   expect(oracle,row.name).toBe(row.protected);
   expect(remoteCleanProtectedNameV1(row.name),row.name).toBe(oracle);
   const files={status:()=>({directory:true,symbolicLink:false}),refusal:async()=>undefined,remove:(path:string)=>removed.push(path)};
   const result=await cleanRemoteRootsV1({base:"/overlay",checkout:"/checkout",stores:[],names:[row.name],files});
   expect(result.removed.length,row.name).toBe(oracle?0:1);
   if(oracle)expect(result.kept,row.name).toEqual([{name:row.name,reason:"protected"}]);
  }
  expect(removed).toEqual(["/overlay/o-unknown","/overlay/lane-retired"]);
 } finally {db.close();}
});
