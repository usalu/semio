/** 📡️ Records the scheduler's load table, read-only: one JSON line per round. Usage: bun load-table-record.ts <rounds> <seconds between> (output on stdout). */
const root="/Users/ueli/Documents/semio",base=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts";
const {readRemoteExecutionFleetLoadV1}=await import(base),rounds=Number(process.argv[2]??1),pause=Number(process.argv[3]??30)*1000;
for(let round=0;round<rounds;round++){
 try{
  const got=await readRemoteExecutionFleetLoadV1({root,environment:process.env,timeoutMilliseconds:15000}),at=Date.now();
  console.log(JSON.stringify({at,machines:(got?.table.machines??[]).map((row:any)=>({origin:row.origin,free:row.freeMegabytes,queued:row.queued,pressure:row.pressure,age:row.ageSeconds,code:row.code,headroom:row.headroom,running:row.running,state:row.worker.state,why:row.worker.why?.code,available:row.availableMegabytes??row.need?.availableMegabytes,room:row.need?.ledger?.roomMegabytes,limit:row.need?.ledger?.limit,floor:row.need?.floorMegabytes,admits:row.need?.admits}))}));
 }catch(error){console.log(JSON.stringify({at:Date.now(),error:String((error as Error).message).slice(0,200)}));}
 if(round+1<rounds)await Bun.sleep(pause);
}
process.exit(0);
