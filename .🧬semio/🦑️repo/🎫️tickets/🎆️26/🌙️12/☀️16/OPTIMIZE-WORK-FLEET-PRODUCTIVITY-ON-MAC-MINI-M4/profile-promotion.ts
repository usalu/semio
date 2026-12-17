import{promoteLiveTreeV1,discardStagedLiveTreeV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts";
const root="/Users/ueli/Documents/semio",entry=process.argv[2]??"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️entry/🟦️.ts",t0=performance.now(),marks:[string,number][]=[];
const rss=()=>Math.round(process.memoryUsage().rss/1048576);let peak=0;const timer=setInterval(()=>{peak=Math.max(peak,rss());},50);
let result:any;try{result=await promoteLiveTreeV1(root,entry,process.env,text=>process.stderr.write(text.slice(0,160)),undefined,{stage:true,...(process.env.PROFILE_STORE?{isolatedStore:process.env.PROFILE_STORE}:{}),step:name=>{marks.push([name,Math.round(performance.now()-t0)]);}});}catch(error:any){result={status:'threw:'+String(error.message).slice(0,300),pointer:{files:0,bytes:0},captures:0};}
clearInterval(timer);
console.log(JSON.stringify({entry:entry.split("/").slice(-2).join("/"),status:result.status,files:result.pointer.files,bytes:result.pointer.bytes,captures:result.captures,totalMs:Math.round(performance.now()-t0),peakRssMiB:peak,marks}));
if(result.status==="staged")discardStagedLiveTreeV1(root,entry,result);
