import {readFileSync,writeFileSync} from "node:fs";
const L="/Users/ueli/Documents/semio/🧰️framework/",m:any=await import(L+"🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts"),policy=m.readHostCapacityPolicyV1(JSON.parse(readFileSync(L+"🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json","utf8")).hostCapacity),NOW=1_800_000_000_000;
let s=20261231;const r=()=>{s=(s*1103515245+12345)&0x7fffffff;return s/0x7fffffff;},pick=<T,>(a:T[]):T=>a[Math.floor(r()*a.length)]!;
const out:any[]=[];
for(let n=0;n<40000;n++){
 const total=pick([16384,16384,16384,32768]),pressure=pick(["normal","normal","warn","critical"]),swap=pick([0,0,2000,6000]);
 const ledger=Array.from({length:Math.floor(r()*7)},(_,i)=>{const reserved=pick([256,340,512,768,1024,1500,3000,6000]);return {id:"g"+i,pid:100+i,startMs:1,bootAtMs:1,operation:pick(["interactive-service","command","command","cargo-build"]),priority:pick(["interactive","batch"]),reservedMegabytes:reserved,observedMegabytes:Math.floor(reserved*r()),jobs:1,cpu:1,admittedAtMs:NOW-pick([5,60,250,299,300,900,7200])*1000,...r()<.12&&reserved>1024?{admission:{reason:"lane-loan",rule:"room",availableMegabytes:0,spareMegabytes:0,ahead:0}}:{}};});
 const q=Array.from({length:1+Math.floor(r()*5)},(_,i)=>{const mb=pick([256,340,512,768,1024,2000,3000,5000]);return {pid:1000+i,startMs:1,arrivedAtMs:NOW-Math.floor(r()*2400)*1000,request:{id:"w"+i,operation:"command",priority:pick(["interactive","batch"]),minimumJobs:1,preferredJobs:1,fixedMegabytes:mb,perJobMegabytes:0,minimumMegabytes:mb,cpuPerJob:1}};});
 const host={version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:Math.floor(total*(.08+.6*r())),pressure,load:null,swapUsedMegabytes:swap,swapOutMegabytesPerSecond:0,openFiles:100,openFilesMaximum:100000,attachedImages:null};
 const e=m.evaluateHostCapacityV1(policy,host,ledger,q,NOW),adm=e.decisions.filter((x:any)=>x.verdict==="admit");
 out.push({old:ledger.some((g:any)=>g.reservedMegabytes<=1024&&NOW-g.admittedAtMs>=300000),key:JSON.stringify(e.decisions),n:adm.length,mb:adm.reduce((a:number,x:any)=>a+x.reservedMegabytes,0),large:adm.filter((x:any)=>q.find((w:any)=>w.request.id===x.id)!.request.fixedMegabytes>1024).length,smallMb:adm.filter((x:any)=>x.reason==="light-lane").reduce((a:number,x:any)=>a+x.reservedMegabytes,0),pressure,total,after:ledger.reduce((a:number,g:any)=>a+g.reservedMegabytes,0),admittedAny:adm.length>0});
}
writeFileSync(process.env.OUT!,JSON.stringify(out));
