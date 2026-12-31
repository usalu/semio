const R="/Users/ueli/Documents/semio",{evaluateHostCapacityV1}=await import(R+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts");
const policy=(await Bun.file(R+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json").json()).hostCapacity,now=1e10;
const g=(id:string,op:string,r:number,o:number,p="interactive")=>({id,operation:op,jobs:1,cpu:1,reservedMegabytes:r,observedMegabytes:o,admittedAtMs:now-3e6,priority:p,pid:Number(id.slice(1)),startMs:1,bootAtMs:1});
const services=[381,379,370,370,368,368,368,367].map((m,i)=>g("g"+(10+i),"interactive-service",m,m-128)),build=g("g30","run",2481,1900,"batch");
const w=(id:string,op:string,f:number,l:number,s:number,pid:number,x={})=>({request:{id,operation:op,priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:f,perJobMegabytes:0,cpuPerJob:1,...l<f?{minimumMegabytes:l}:{},...x},pid,startMs:1,arrivedAtMs:now-s*1000,weight:1});
const n:Record<string,number>={},ex:string[]=[];
for(const [ln,ledger] of [["services+build",[...services,build]],["build",[build]],["services",services]] as const)for(const pressure of ["normal","warn"])for(let a=2200;a<=8000;a+=200)for(const head of [[3832,1788],[4944,4944],[8763,3945],[1536,1536]])for(const hw of [20,100,400,2000])for(const tw of [5,60,400]){
 const host={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:a,pressure,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:3,openFiles:1000,openFilesMaximum:245760,attachedImages:0};
 const d=(x:object)=>evaluateHostCapacityV1(policy,host,ledger,[w("head","cargo",head[0]!,head[1]!,hw,50),w("test","test-file",768,512,tw,54,x)],now);
 const u=d({}),m=d({light:true}),q=(e:any,i:string)=>e.decisions.find((r:any)=>r.id===i),k=q(u,"test").verdict+"("+q(u,"test").reason+") -> "+q(m,"test").verdict+"("+q(m,"test").reason+")"+(q(u,"head").verdict!==q(m,"head").verdict?" HEAD "+q(u,"head").verdict+"->"+q(m,"head").verdict:"");
 n[k]=(n[k]??0)+1;if(q(u,"test").verdict==="wait"&&q(m,"test").verdict==="admit"&&ex.length<4)ex.push([ln,pressure,a,head,hw,tw,"spare",u.headroomMegabytes].join(" "));
}
for(const [k,v] of Object.entries(n).sort((a,b)=>b[1]-a[1]))console.log(v,k);console.log(ex.join("\n"));
