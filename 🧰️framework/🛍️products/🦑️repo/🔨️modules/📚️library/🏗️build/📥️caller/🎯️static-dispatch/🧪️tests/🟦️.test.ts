import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withStaticProducerDispatchV1} from "../🟦️.ts";

test("ordinary producer retains control and observer; scoped static producer fails closed",async()=>{
 const db=new Database(":memory:");try{for(const row of cases){
  const expected=db.query("SELECT ?1=0 AND ?2=0 AS accepted").get(Number("producerTask" in row.capabilities),Number("producerSourceGrant" in row.capabilities)) as {accepted:number};expect(Boolean(expected.accepted)).toBe(row.accepted);
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:static",maximumElapsedMilliseconds:10000},row.capabilities,Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"test:static",0),observer=async()=>{},calls:unknown[]=[];const work=()=>withStaticProducerDispatchV1(invocation,control,observer,async(actual,published)=>{calls.push(actual,published);return 42;});if(row.accepted){expect(await work()).toBe(42);expect(calls).toEqual([control,observer]);}else{await expect(work()).rejects.toThrow();expect(calls).toEqual([]);}});
 }}finally{db.close();}
});
