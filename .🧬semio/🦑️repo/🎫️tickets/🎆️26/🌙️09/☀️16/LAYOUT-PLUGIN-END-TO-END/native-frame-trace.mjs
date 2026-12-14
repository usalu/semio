import {createReadStream} from "node:fs";
import {createInterface} from "node:readline";
import {pathToFileURL} from "node:url";

const stages=["start","packet","gpu_complete","committed"];
const marker="[TRACE] renderer frame-link ";
const integer=/^[0-9]+$/u;

function frameTrace(){
 const groups=new Map();
 return {
  accept(line){
   const offset=line.indexOf(marker);
   if(offset<0)return;
   const fields=new Map(line.slice(offset+marker.length).split(/\s+/u).filter(field=>field.includes("=")).map(field=>field.split("=",2)));
   const stage=fields.get("stage"),frame=fields.get("frame"),scene=fields.get("scene"),preview=fields.get("preview"),timestamp=Number(fields.get("time_ms"));
   if(!stages.includes(stage)||![frame,scene,preview].every(value=>typeof value==="string"&&integer.test(value))||!Number.isFinite(timestamp)||timestamp<0)return;
   const id=JSON.stringify([frame,scene,preview]);
   const group=groups.get(id)??{frame,scene,preview,stamps:new Map(),conflict:false};
   if(group.stamps.has(stage)&&group.stamps.get(stage)!==timestamp)group.conflict=true;
   if(stage==="committed"&&integer.test(fields.get("operation"))){
    const operation=fields.get("operation");
    if(group.rasterOperation!==undefined&&group.rasterOperation!==operation)group.conflict=true;
    group.rasterOperation=operation;
   }
   group.stamps.set(stage,timestamp);
   groups.set(id,group);
  },
  summary(){
   const committed=[];
   let gpuWithoutCommit=0,commitWithoutCompleteChain=0;
   for(const {frame,scene,preview,stamps,conflict,rasterOperation} of groups.values()){
    const [start,packet,gpu,commit]=stages.map(stage=>stamps.get(stage));
    if(gpu!==undefined&&commit===undefined)gpuWithoutCommit++;
    if(commit===undefined)continue;
    if(conflict||start===undefined||packet===undefined||gpu===undefined||packet<start||gpu<packet||commit<gpu){
     commitWithoutCompleteChain++;
     continue;
    }
    committed.push({frame,scene,preview,preparationMilliseconds:packet-start,gpuMilliseconds:gpu-packet,acknowledgementMilliseconds:commit-gpu,totalMilliseconds:commit-start,...rasterOperation===undefined?{}:{rasterOperation}});
   }
   return {committed,gpuWithoutCommit,commitWithoutCompleteChain};
  },
 };
}

export function summarizeNativeFrameTrace(lines){
 const trace=frameTrace();
 for(const line of lines)trace.accept(line);
 return trace.summary();
}

if(process.argv[1]&&pathToFileURL(process.argv[1]).href===import.meta.url){
 if(process.argv.length!==3)throw Error("Usage: native-frame-trace.mjs <captured diagnostic log>");
 const trace=frameTrace();
 const lines=createInterface({input:createReadStream(process.argv[2]),crlfDelay:Infinity});
 for await(const line of lines)trace.accept(line);
 const result=trace.summary();
 console.log(JSON.stringify(result,null,2));
 if(!result.committed.length)process.exitCode=1;
}
