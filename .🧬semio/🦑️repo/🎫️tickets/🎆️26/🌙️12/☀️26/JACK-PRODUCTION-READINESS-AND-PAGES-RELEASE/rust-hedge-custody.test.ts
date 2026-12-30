import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {setImmediate as nextTurn} from "node:timers/promises";
import {resolve} from "node:path";
import cases from "./rust-hedge-custody.json";

const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🚦️gate/🏇️hedge/🟦️.ts";
const {rustHedgeV1}=await import(resolve(process.env.JACK_RUST_HEDGE_SOURCE??owner)) as typeof import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🚦️gate/🏇️hedge/🟦️.ts");
const complete={kind:"done",worker:"worker",seconds:1,exitCode:0,errors:{},built:[],tail:""} as const;
const fault=Object.assign(new Error("fleet port failed"),{code:"fleet-error"});

for(const row of cases)test(`held overlay drains after ${row.fleet}, parent cancellation ${row.cancelParent}`,async()=>{
 const fleet=Promise.withResolvers<typeof complete>(),entered=Promise.withResolvers<void>(),release=Promise.withResolvers<void>(),parent=new AbortController();
 let local:AbortSignal|undefined,settled=false;
 const outcome=rustHedgeV1<{signal?:string}>({hedge:{queuedSeconds:0,executingSeconds:0},after:async()=>{},signal:parent.signal,fleet:()=>fleet.promise,local:async signal=>{
  local=signal;
  entered.resolve();
  await release.promise;
  signal.throwIfAborted();
  return {};
 }}).then(value=>{settled=true;return value.kind;},error=>{settled=true;return (error as {code?:string}).code;});
 await entered.promise;
 if(row.fleet==="done")fleet.resolve(complete);else fleet.reject(fault);
 await nextTurn();
 const beforeRelease={localAborted:local?.aborted===true,settled};
 if(row.cancelParent)parent.abort();
 release.resolve();
 const result=await outcome;
 using oracle=new Database(":memory:");
 const independent=oracle.query(`select 1 as localAborted, 0 as settled, case
  when ?1 then 'cancelled' when ?2 = 'throws' then 'fleet-error' else 'fleet' end as terminal`).get(Number(row.cancelParent),row.fleet) as {localAborted:number;settled:number;terminal:string};
 expect(independent.terminal).toBe(row.expected);
 expect({localAborted:Number(beforeRelease.localAborted),settled:Number(beforeRelease.settled),terminal:result}).toEqual(independent);
});
