import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {tmpdir} from "node:os";
import {join} from "node:path";
const {createRelayFetchV1} = await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🔌️keep-alive/🚇️relay/🟦️.ts")).href);
const path=process.platform==="win32"?"\\\\.\\pipe\\semio-gis-relay-repro-"+process.pid:join(process.platform==="darwin"?"/tmp":tmpdir(),"semio-gis-relay-repro-"+process.pid+".sock");
let through=0,unexpected=0;
process.on("uncaughtException",error=>{
 if(++unexpected===1) console.error(error.code,error.stack?.split("\n").slice(1,8).join("\n"));
 if(unexpected>8)process.exit(3);
});
const client=createRelayFetchV1({path,clientSockets:2,exists:()=>true,direct:async()=>{++through;return new Response("direct");}});
const calls=Array.from({length:64},()=>client("http://127.0.0.1:9/item"));
const limit=setTimeout(()=>{console.error("time budget",through,unexpected);process.exit(4);},3000);
await Promise.all(calls);
await new Promise(resolve=>setTimeout(resolve,100));
clearTimeout(limit);
console.log(JSON.stringify({through,unexpected}));
process.exit(through===64&&unexpected===0?0:1);
