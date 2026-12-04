import {readFileSync} from "node:fs";
import {observeProcessLinesV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
const [binary,path]=process.argv.slice(2);
if(!binary||!path)throw Error("transport probe paths required");
const body=readFileSync(path),timings:Record<string,number[]>={startup:[],transport:[]};
for(let round=0;round<20;round++){
 for(const count of round%2?[2,0]:[0,2]){
  async function* frames(){for(let index=0;index<count;index++)yield body;}
  let observed:string|undefined;
  const start=performance.now(),exit=await observeProcessLinesV1(binary,[],AbortSignal.timeout(2000),line=>{observed=line;},frames());
  const elapsed=performance.now()-start;
  if(exit!==0||observed!==String(body.length*count))throw Error("incorrect transported byte count");
  if(round>=3)timings[count===0?"startup":"transport"]!.push(elapsed);
 }
}
console.log(JSON.stringify({bodyBytes:body.length,timings}));
