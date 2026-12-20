import {startHostedRemoteCacheV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🏠️hosted/🟦️.ts";
const started=Date.now(),abort=new AbortController();
setTimeout(()=>abort.abort(new Error("probe window over")),Number(process.env.PROBE_MS??150000));
const hosted=await startHostedRemoteCacheV1({environment:process.env,signal:abort.signal,port:0,onUnavailable:(reason,detail)=>console.log("unavailable",reason,detail)});
console.log(JSON.stringify({ms:Date.now()-started,url:hosted?.url}));
await hosted?.stop();
