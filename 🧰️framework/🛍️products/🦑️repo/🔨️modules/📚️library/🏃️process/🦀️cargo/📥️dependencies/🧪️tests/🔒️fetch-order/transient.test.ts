import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {loadProductFunctionsSyncV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import cases from "./transient.json" with {type:"json"};

test("transient registry proof admits only complete locked sources",async()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){const receipt={locks:[],registry:{}},calls:string[]=[];
  const fn=loadProductFunctionsSyncV1(new URL("../../🟢️ready/💾️storage/🟦️.ts",import.meta.url),["captureTransientFetchedV1"],{readyRootV1:()=>"/source",ownedSource:(_root:string,path:string)=>path,hash:()=>"a".repeat(64),captureFetchedV1:async()=>{calls.push("capture");return row.receipt?receipt:undefined;},fetchedReceiptRowsV1:async()=>[],fetchedHoldsV1:async()=>true,UnsupportedReadySource:class extends Error{}}).captureTransientFetchedV1;
  const actual=await fn({requests:[{manifest:"Cargo.toml",args:row.locked?["fetch","--locked"]:["fetch"]}],home:"/home"},{},async()=>{calls.push("source");return row.sources;});
  const oracle=db.query("select ?1 and ?2 and ?3 accepted").get(row.locked,row.receipt,row.sources) as {accepted:number};expect(Boolean(actual),row.name).toBe(row.accepted);expect(Boolean(actual),row.name).toBe(Boolean(oracle.accepted));if(!row.locked)expect(calls).toEqual([]);
 }}finally{db.close();}
});
