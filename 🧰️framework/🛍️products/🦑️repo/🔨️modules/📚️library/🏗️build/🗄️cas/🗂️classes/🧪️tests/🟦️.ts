import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_ADMISSION_V1} from "../../⚖️budget/🟦️.ts";
import {CAS_STORAGE_CLASSES_V1,casClassReclaimPlanV1,casClassUsageV1,casEntryReclaimableV1,casPeakReservationV1,type CasStorageClassV1,type CasStorageEntryV1} from "../🟦️.ts";

const G=1073741824,NOW=10_000_000,COLD=CAS_STORAGE_CLASSES_V1.coldMilliseconds;
const entry=(id:string,cls:CasStorageClassV1,bytes:number,age:number,extra:Partial<CasStorageEntryV1>={}):CasStorageEntryV1=>({id,cls,bytes,accessMs:NOW-age,owner:"o-"+id,ownerAlive:false,leaseUntilMs:null,...extra});
const oracleOf=(plans:unknown[],reservations:unknown[]):{plans:{picks:[string,string,number][];freed:number;short:number}[];reservations:[string,string,number,string[]][]}=>{
 const dir=mkdtempSync(join(tmpdir(),"cas-classes-")),path=join(dir,"f.json");
 try{writeFileSync(path,JSON.stringify({policy:CAS_STORAGE_CLASSES_V1,admission:CAS_ADMISSION_V1,plans,reservations}));return JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}).stdout);}
 finally{rmSync(dir,{recursive:true,force:true});}
};

test("the declared budgets of the classes sum to the whole cap and the soft floor lies below the budgets' sum",()=>{
 expect(CAS_STORAGE_CLASSES_V1.classes.reduce((sum,row)=>sum+row.budgetBasisPoints,0)).toBe(10000);
 expect(CAS_STORAGE_CLASSES_V1.softFloorBasisPoints).toBeLessThan(10000);
});

test("eviction order table: cold scratch, warm scratch, receipt, pinned, oldest first; leased and owned entries never",()=>{
 const entries=[
  entry("pin-old","pinned",G,9000),entry("rec-old","receipt",G,8000),entry("scr-warm","scratch",G,100),entry("scr-cold-new","scratch",G,COLD+10),entry("scr-cold-old","scratch",G,COLD+500),
  entry("scr-leased","scratch",G,COLD+900,{leaseUntilMs:NOW+1}),entry("pin-live","pinned",G,99999,{ownerAlive:true}),entry("rec-live","receipt",G,99999,{ownerAlive:true}),entry("pin-leased","pinned",G,99999,{leaseUntilMs:NOW+5000}),
  entry("scr-lease-ended","scratch",G,COLD+1,{ownerAlive:true,leaseUntilMs:NOW}),
 ];
 const plan=casClassReclaimPlanV1({entries,capBytes:1000*G,needBytes:5*G,nowMs:NOW});
 expect(plan.picks.map(pick=>pick.id)).toEqual(["scr-cold-old","scr-cold-new","scr-lease-ended","scr-warm","rec-old"]);
 expect(plan.shortfallBytes).toBe(0);
 const all=casClassReclaimPlanV1({entries,capBytes:1000*G,needBytes:100*G,nowMs:NOW}).picks.map(pick=>pick.id);
 expect(all).not.toContain("scr-leased");expect(all).not.toContain("pin-live");expect(all).not.toContain("rec-live");expect(all).not.toContain("pin-leased");
 expect(all.slice(-2)).toEqual(["rec-old","pin-old"]);
});

test("a class over its own budget gives back first; cold scratch goes at the soft floor without any need",()=>{
 const over=casClassReclaimPlanV1({entries:[entry("r1","receipt",30*G,5000),entry("r2","receipt",30*G,4000),entry("s1","scratch",G,10)],capBytes:100*G,needBytes:0,nowMs:NOW});
 expect(over.picks).toEqual([{id:"r1",reason:"budget",bytes:30*G},{id:"r2",reason:"budget",bytes:30*G}]);
 const floor=casClassReclaimPlanV1({entries:[entry("p","pinned",60*G,10),entry("s-cold","scratch",5*G,COLD+1),entry("s-warm","scratch",5*G,10)],capBytes:100*G,needBytes:0,nowMs:NOW});
 expect(floor.picks.map(pick=>[pick.id,pick.reason])).toEqual([["s-cold","soft-floor"]]);
});

test("usage is metered per class and reclaimability follows lease and owner",()=>{
 const rows=[entry("a","pinned",3*G,1),entry("b","scratch",2*G,1,{leaseUntilMs:NOW+1}),entry("c","scratch",G,1)],usage=casClassUsageV1(rows,10*G,NOW);
 expect(usage.pinned.bytes).toBe(3*G);expect(usage.scratch).toMatchObject({bytes:3*G,leasedBytes:2*G,over:true});expect(usage.pinned.over).toBe(false);
 expect(rows.map(row=>casEntryReclaimableV1(row,NOW))).toEqual([true,false,true]);
});

function lcg(seed:number):()=>number{let s=seed>>>0;return()=>{s=(Math.imul(s,1664525)+1013904223)>>>0;return s/4294967296;};}
test("plans and peak reservations equal an independent python rendering on 400 seeded cases and never pick a leased entry",()=>{
 const rnd=lcg(1201),pick=<T>(rows:readonly T[]):T=>rows[Math.floor(rnd()*rows.length)]!,int=(max:number):number=>Math.floor(rnd()*max);
 const mk=():{entries:CasStorageEntryV1[];capBytes:number;externalBytes:number;needBytes:number;nowMs:number}=>{
  const entries:CasStorageEntryV1[]=[];for(let i=0,n=int(14);i<n;i++)entries.push(entry("e"+i,pick(["pinned","receipt","scratch"] as const),(1+int(40))*G/4,int(3*COLD),{ownerAlive:rnd()<0.3,leaseUntilMs:rnd()<0.25?NOW+(rnd()<0.5?-1000:1000):null}));
  return{entries,capBytes:(20+int(80))*G,externalBytes:int(5)*G,needBytes:int(30)*G,nowMs:NOW};
 };
 const plans=Array.from({length:200},mk),reservations=Array.from({length:200},()=>{const base=mk();return{...base,nativeLinkBytes:int(20)*G,wasmOutputBytes:int(5)*G,reservedBytes:int(4)*G,freeBytes:(1+int(150))*G,reserveBytes:(1+int(10))*G};});
 const oracle=oracleOf(plans,reservations);
 plans.forEach((row,i)=>{
  const mine=casClassReclaimPlanV1(row),theirs=oracle.plans[i]!;
  expect(mine.picks.map(p=>[p.id,p.reason,p.bytes])).toEqual(theirs.picks);expect(mine.freedBytes).toBe(theirs.freed);expect(mine.shortfallBytes).toBe(theirs.short);
  for(const p of mine.picks)expect(casEntryReclaimableV1(row.entries.find(e=>e.id===p.id)!,NOW)).toBe(true);
 });
 reservations.forEach((row,i)=>{const v=casPeakReservationV1(row,CAS_ADMISSION_V1);expect([v.action,v.reason,v.needBytes,v.plan.picks.map(p=>p.id)] as [string,string,number,string[]]).toEqual(oracle.reservations[i]!);});
});

test("a peak that does not fit waits when only leased entries could free it, reclaims scratch first otherwise, starts when it fits",()=>{
 const base={nativeLinkBytes:8*G,wasmOutputBytes:2*G,reservedBytes:0,reserveBytes:2*G,capBytes:50*G,nowMs:NOW};
 const held=[entry("l","scratch",40*G,10,{leaseUntilMs:NOW+1}),entry("p","pinned",5*G,10,{ownerAlive:true})];
 expect(casPeakReservationV1({...base,freeBytes:30*G,entries:held},CAS_ADMISSION_V1)).toMatchObject({action:"wait",reason:"nothing-evictable"});
 const cold=[entry("c","scratch",6*G,COLD+1),entry("p","pinned",30*G,10,{ownerAlive:true})];
 const verdict=casPeakReservationV1({...base,freeBytes:30*G,entries:cold,capBytes:40*G},CAS_ADMISSION_V1);
 expect(verdict.action).toBe("reclaim");expect(verdict.plan.picks.map(p=>p.id)).toEqual(["c"]);
 expect(casPeakReservationV1({...base,freeBytes:90*G,entries:[],capBytes:90*G},CAS_ADMISSION_V1)).toMatchObject({action:"start",reason:"fits",peakBytes:10*G});
});
