import {expect,test} from "bun:test";
import {hostCapacityDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {runCacheLedgerV1} from "../../⌨️command/🟦️.ts";
import guard from "../../🧱️scratch-checkout/🧪️tests/🔣️.json" with {type:"json"};

const unused=null as never;
for(const row of guard.cases)test("the collector command really collects only from a real checkout and plans a dry run in a copy, "+row.name,async()=>{
 const ran:(readonly string[])[]=[],said:string[]=[],before=process.exitCode,environment=Object.fromEntries(Object.entries(row.environment).map(([name,value])=>[name,(value as string).replace("{ledger}",hostCapacityDirectoryV1({},process.platform,guard.home))]));
 process.exitCode=0;
 try{
  await runCacheLedgerV1(row.workspace,["gc"],unused,unused,{environment,home:guard.home,write:line=>said.push(line),collect:async(_root,args)=>{ran.push(args);}});
  expect([process.exitCode,ran,said.length]).toEqual(row.reason===null?[0,[["gc"]],0]:[3,[["gc","--dry-run"]],1]);
 }finally{process.exitCode=before??0;}
});
