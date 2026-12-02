import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
import {Database} from "bun:sqlite";
import fixture from "./warden-growth-fixture.json";
const file=process.cwd()+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
const source=readFileSync(file,"utf8");
const marker=" const children=new Map<number,number[]>();for(const row of rows){const list=children.get(row.parent)??[];list.push(row.pid);children.set(row.parent,list);}";
const start=source.indexOf("export function grantedWardenSubjectsV1"), position=source.indexOf(marker,start);
if(position<0)throw Error("source changed");
const addition=` const valid=grants.filter(grant=>{const row=byPid.get(grant.pid);return row!==undefined&&(grant.startMs===undefined||Math.abs(nowMs-row.elapsedSeconds*1000-grant.startMs)<=startToleranceMilliseconds);}),byId=new Map(valid.map(grant=>[grant.id,grant] as const)),linked=new Set<string>();
 for(const growth of valid){
  const parent=byId.get(growth.parentId??"");if(parent===undefined||parent.pid===growth.pid)continue;
  const seen=new Set<number>();let at=byPid.get(growth.pid)?.parent,descends=false;
  while(at!==undefined&&!seen.has(at)){if(at===parent.pid){descends=true;break;}seen.add(at);at=byPid.get(at)?.parent;}
  if(descends){const key=String(growth.pid)+":"+parent.id;if(!linked.has(key)){linked.add(key);booked.set(growth.pid,(booked.get(growth.pid)??0)+parent.reservedMegabytes);}booked.set(parent.pid,(booked.get(parent.pid)??0)+growth.reservedMegabytes);}
 }
`;
let candidate=source.slice(0,position)+addition+source.slice(position);
candidate=candidate.replaceAll(/(from\s+["'])(\.{1,2}\/[^"']+)(["'])/g,(_match,a,b,c)=>a+new URL(b,pathToFileURL(file)).href+c);
const code=new Bun.Transpiler({loader:"ts"}).transformSync(candidate);
const candidateModule=await import("data:text/javascript;base64,"+Buffer.from(code).toString("base64"));
const live=await import(pathToFileURL(file).href);
const row=(pid:number,parent:number,mb:number)=>({pid,parent,group:1,memoryKilobytes:mb*1024,stopped:false,elapsedSeconds:1,start:String(pid),command:"worker"});
const rows=[row(10,1,100),row(11,10,fixture.worker),row(12,10,100)], subject=(pid:number,mb:number)=>({id:String(pid),pid,kind:"worker",rank:1,elapsedSeconds:1,megabytes:mb,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true});
const grants=[{id:"parent",pid:10,reservedMegabytes:fixture.parent},{id:"growth",pid:11,reservedMegabytes:fixture.growth,parentId:"parent"},{id:"independent",pid:12,reservedMegabytes:fixture.independent}];
const run=(mod:any)=>mod.grantedWardenSubjectsV1(rows,[subject(11,fixture.worker),subject(12,100)],grants,1000);
const old=run(live),next=run(candidateModule),lookup=(xs:any[],pid:number)=>xs.find(x=>x.pid===pid).grantMegabytes;
const extra=[...grants,{id:"extra",pid:11,reservedMegabytes:10,parentId:"parent"}];
const repeated=candidateModule.grantedWardenSubjectsV1(rows,[subject(11,fixture.worker),subject(12,100)],extra,1000);
if(lookup(repeated,11)!==fixture.parent+fixture.growth+10||lookup(repeated,10)!==fixture.parent+fixture.growth+10)throw Error("multiple growth grants were miscounted");
const unrelated=candidateModule.grantedWardenSubjectsV1(rows,[subject(11,fixture.worker),subject(12,100)],[...grants.slice(0,2),{...grants[2],parentId:"growth"}],1000);
if(lookup(unrelated,12)!==fixture.independent)throw Error("non-ancestor grant was combined");
const db=new Database(":memory:");const q=db.query("select ?1 + ?2 as total");const expected=(q.get(fixture.parent,fixture.growth) as {total:number}).total;db.close();
if(lookup(old,11)!==fixture.growth||lookup(next,11)!==expected||lookup(next,12)!==fixture.independent||lookup(next,10)!==expected)throw Error(JSON.stringify({old,next,expected}));
const host={totalMegabytes:16384,availableMegabytes:2200,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:4096,swapVolumeFreeMegabytes:50000};
const decide=(mod:any,subjects:any[])=>mod.decideHostWardenV1(mod.HOST_WARDEN_POLICY_V1,host,subjects,{level:"calm",calmTicks:10}).actions;
const red=decide(live,old.filter((s:any)=>s.pid===11)),green=decide(candidateModule,next.filter((s:any)=>s.pid===11));
if(!red.some((a:any)=>a.action==="suspend")||green.some((a:any)=>a.action==="suspend"))throw Error(JSON.stringify({red,green}));
const excess=decide(candidateModule,[{...next.find((s:any)=>s.pid===12),megabytes:fixture.over}]);
if(!excess.some((a:any)=>a.action==="suspend"))throw Error(JSON.stringify(excess));
console.log(JSON.stringify({old:lookup(old,11),repaired:lookup(next,11),independent:lookup(next,12),parent:lookup(next,10),red,green}));
