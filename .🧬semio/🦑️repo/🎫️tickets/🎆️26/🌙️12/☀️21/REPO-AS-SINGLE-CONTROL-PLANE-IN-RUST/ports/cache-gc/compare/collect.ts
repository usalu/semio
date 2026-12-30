/** ⚖️ The TypeScript collector's plan of this machine, with ports that only read: no lease ticket, no probe file, no image reader, no delegate, no removal. */
import {cacheLedgerV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {cacheRunnerPortsV1,collectCacheV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts";
import {cacheCapturePortsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📸️captures/🟦️.ts";

const workspace=process.argv[2]!,asked:string[]=[],lines:string[]=[],began=Date.now(),abort=new AbortController();
const refuse=async():Promise<boolean>=>{throw Error("A comparison removes nothing");};
const ports=cacheRunnerPortsV1({signal:abort.signal,progress:async()=>{},exclusive:async()=>({release:()=>{}}),sqliteFree:async file=>{asked.push(file);return true;},atimeReliable:async()=>true,compilersActive:async()=>false,captures:{...cacheCapturePortsV1(workspace),retire:refuse}});
const result=await collectCacheV1(workspace,cacheLedgerV1(),{dryRun:true},ports,{language:"en",write:line=>{lines.push(line);}});
process.stdout.write(JSON.stringify({seconds:(Date.now()-began)/1000,plans:result.plans.map(plan=>({id:plan.id,total:plan.totalBytes,removals:plan.removals.map(row=>[row.name,row.bytes,row.reason]),kept:plan.kept.map(row=>[row.name,row.reason])})),asked,lines}));
