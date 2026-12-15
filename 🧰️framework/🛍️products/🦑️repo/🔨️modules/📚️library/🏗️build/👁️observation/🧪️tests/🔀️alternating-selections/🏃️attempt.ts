import{observeInference,observedFs}from"../../🟨️.mjs";
import{ownerRecordKeyV1}from"../../../🕸️graph/📥️inference/📦️project-nodes/📋️present/🟨️.mjs";
const root=process.argv[2]!,count=Number(process.argv[3]),suffix=process.argv[4]??"",selection=suffix===""?{}:{selectedTargets:[suffix]},calls:number[]=[];
for(let index=0;index<count;index++)await observeInference({cachePath:`${root}/inference/np/${ownerRecordKeyV1(`owner-${index}`,selection)}.json`,key:`restart-reuse-${index}${suffix}`,reusable:(value:unknown)=>(value as {suffix:string}).suffix===suffix},()=>{calls.push(index);return{text:observedFs.readFileSync(`${root}/src/${index}.txt`,"utf8"),suffix};});
process.stdout.write(JSON.stringify(calls));
