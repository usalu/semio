/** 🔢️ The unit cache counters each machine reports to the scheduler, with the reasons for units that were not cached. Read only. Usage, from the checkout root on the hub: bun unit-counters.ts [<worker>...] */
const {readRemoteExecutionFleetLoadV1}=await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts");
const load=await readRemoteExecutionFleetLoadV1({root:process.cwd(),environment:process.env,timeoutMilliseconds:20000}) as any,want=process.argv.slice(2);
for(const row of load?.table?.machines??[])if(want.length===0||want.includes(row.origin))console.log(row.origin,JSON.stringify({unit:row.counters.unit,spool:row.counters.spool,skip:row.counters.skipReasons}));
