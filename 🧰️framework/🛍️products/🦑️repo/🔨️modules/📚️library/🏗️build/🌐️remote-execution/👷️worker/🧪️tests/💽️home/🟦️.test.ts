import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {join,resolve} from "node:path";
import {remoteExecutionHomeBlobLimitV1} from "../../🏠️home/🟦️.ts";
import {remoteExecutionBlobBoundBytesV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

test("only the exact owned worker home applies its authored ledger ceiling",()=>{
 const db=new Database(":memory:");
 try{
  const independent=db.query(`select value->>'case' as name, min(value->>'worker',
    case when value->>'path'=value->>'home' then coalesce(value->>'ledger',value->>'worker') else value->>'worker' end) as bound
    from json_each(?) order by key`).all(JSON.stringify(vectors));
  expect(independent).toEqual(vectors.map(row=>({name:row.case,bound:row.bound})));
  const root=resolve("worker-home-fixture");
  for(const vector of vectors){
   const directory=join(root,vector.path),home={directory:join(root,vector.home),budgetBytes:vector.ledger};
   expect(remoteExecutionHomeBlobLimitV1(vector.worker,directory,home),vector.case).toBe(vector.bound);
  }
  expect(remoteExecutionBlobBoundBytesV1({maximumBytes:550,cacheBytes:500,workFreeBytes:200,keepWorkBytes:50,hostFreeBytes:100,hostReserveBytes:150})).toBe(450);
 }finally{db.close();}
});
