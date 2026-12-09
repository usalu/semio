import {readFleetMemoryV1,readFleetRatesV1,readFleetWorkersV1,workerMemoryOfV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🟦️.ts";
import {writeFileSync} from "node:fs";

const now=Number(process.env.ORACLE_NOW??Date.now()),context={root:process.cwd(),environment:process.env,language:(process.env.ORACLE_LANG??"en") as "en"|"de",now:()=>now};
const name=process.argv[2];
if(name==="fixture"){
 const state=(atMs:number,extra:object={})=>({version:1,atMs,mode:"enforce",level:"calm",hold:false,guardMegabytes:2048,dangerMegabytes:1024,host:{availableMegabytes:6000,totalMegabytes:16384,swapUsedMegabytes:10,swapOutMegabytesPerSecond:0,compressedMegabytes:100,pressure:"normal"},subjects:{count:3,megabytes:900},suspended:[1,2],counters:{suspended:4,resumed:3,cancelled:1},lastAlarms:[{atMs:atMs-5000,action:"suspend",kind:"guard",pid:11,owner:"a",megabytes:300,text:{en:"first",de:"erste"}},{atMs:atMs-1000,action:"cancel",kind:"danger",pid:12,owner:"b",megabytes:500,text:{en:"second",de:"zweite"}},{atMs:atMs-1000,action:"resume",kind:"guard",pid:13,owner:"c",megabytes:1,text:{en:"tie",de:"gleich"}}],overhead:{tickMillisecondsP95:2.5,cpuBasisPoints:12,residentMegabytes:40},...extra});
 const at=1_800_000_000_000,cases=[{origin:"worker-1",nowMs:at,mirror:state(at-7500)},{origin:"worker-2",nowMs:at,mirror:{...state(at-90_000),lastAlarms:[],suspended:[],hold:true,level:"danger"}},{origin:"worker-3",nowMs:at,mirror:{version:1,atMs:at-1000,absent:true}},{origin:"worker-4",nowMs:at,mirror:state(at+4000)}];
 writeFileSync(process.argv[3]!,JSON.stringify({version:1,cases:cases.map(row=>({...row,expected:workerMemoryOfV1(row.origin,row.mirror as never,row.nowMs)}))},null,1)+"\n");
}else{
 const readers={workers:readFleetWorkersV1,memory:readFleetMemoryV1,rates:readFleetRatesV1} as const;
 console.log(JSON.stringify(await readers[name as keyof typeof readers](context),null,2));
}
