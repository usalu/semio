import {expect,test} from "bun:test";
import {hostCapacityDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import fixture from "../../../🧹️cache-gc/🧱️scratch-checkout/🧪️tests/🔣️.json" with {type:"json"};
import {guardedFleetCollectorsV1} from "../🟦️.ts";

const own=hostCapacityDirectoryV1({},process.platform,fixture.home);
for(const row of fixture.cases)test("a fake collector, "+row.name,async()=>{
 const asked:boolean[]=[],said:string[]=[],recorded:string[]=[],environment=Object.fromEntries(Object.entries(row.environment).map(([name,value])=>[name,(value as string).replace("{ledger}",own)]));
 const guarded=guardedFleetCollectorsV1(row.workspace,environment,{fake:async({dryRun})=>{asked.push(dryRun);return{bytes:5,items:[{path:"/x",bytes:5,reason:"old"}]};}},line=>said.push(line),{temporary:fixture.temporary,home:fixture.home,record:(_checkout,rows)=>{recorded.push(...rows.map(item=>item.path+" "+item.why));}});
 const outcome=await guarded.fake!({dryRun:false,signal:new AbortController().signal,report:()=>{},advance:()=>{}});
 expect([asked,outcome.bytes,said.length,recorded]).toEqual(row.reason===null?[[false],5,0,["/x old"]]:[[true],0,1,[]]);
});
