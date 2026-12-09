import {judgeFleetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
import {writeFileSync} from "node:fs";

let seed=Number(process.argv[3]??7);
const random=():number=>{seed=(seed*1664525+1013904223)>>>0;return seed/2**32;},pick=<T>(items:readonly T[]):T=>items[Math.floor(random()*items.length)]!,chance=(p:number):boolean=>random()<p;
const now=1_800_000_000_000,hex=(slice:string)=>slice.repeat(256),base=hex("0000"),variants=["0000","1111","2222"],paths=["a.txt","dir/b.txt",".git/HEAD","x/.gitignore","notes/c.md",".git/refs/heads/main","y/z.ts"];
const bucketsOf=(different:readonly number[],value:string):string=>{let out="";for(let bucket=0;bucket<256;bucket++)out+=different.includes(bucket)?value:"0000";return out;};
const scenario=()=>{
 const names=["o1","o2","o3","o4","o5"].slice(0,2+Math.floor(random()*4)),heads:Record<string,{version:1;segment:number;bytes:number;events:number;hlc:string}>={},attestations:Record<string,any>={},retirements:Record<string,any>={},windows:Record<string,any>={};
 for(const name of names)heads[name]={version:1,segment:1,bytes:1000+Math.floor(random()*3)*100,events:5,hlc:"1800000000000-0-"+name};
 const cut=(behind:boolean)=>Object.fromEntries(names.map(name=>[name,{segment:1,bytes:behind&&chance(0.5)?heads[name]!.bytes-100:heads[name]!.bytes}]));
 const useCheckpoints=chance(0.6);
 for(const name of names){
  if(chance(0.08))continue;
  const wall=now-(chance(0.15)?90_000:Math.floor(random()*20_000)),cursors=cut(chance(0.3)),view=chance(0.9)?{staged:0,modified:0,deleted:0,untracked:0,digest:pick(["d1","d1","d2"]),...chance(0.1)?{stale:true}:{}}:null;
  const checkpoint=(extra:object)=>({cursors:cut(true),...chance(0.3)?{until:cut(false)}:{},wallMs:now-(chance(0.1)?90_000:Math.floor(random()*20_000)),...extra});
  attestations[name]={version:1,originId:name,groupId:"g",platform:"macos",wallMs:wall,hlc:"x",sync:chance(0.92),code:pick(["code-aaaaaaaaaaaaaaaa","code-aaaaaaaaaaaaaaaa","code-bbbbbbbbbbbbbbbb"]),cursors,files:3,manifest:pick(["m1","m1","m2"]),head:chance(0.9)?{ref:"main",commit:pick(["c1","c1","c2"])}:null,indexTree:chance(0.85)?pick(["t1","t1","t2"]):null,view,guards:chance(0.7)?{version:pick(["2","2","2","3",null]),pins:pick(["p1","p1","p2"]),volume:{caseInsensitive:chance(0.15),normalisationInsensitive:chance(0.1),symlinks:chance(0.9),longPaths:null},infoExclude:0,caseIgnore:0,caseMismatch:chance(0.1)?1:0,trackedIgnored:0,trackedRefused:0,links:chance(0.2)?2:0,overBudget:chance(0.1)?4:0,modeMismatch:null}:null,latency:{},queue:{incoming:chance(0.15)?2:0},
   ...useCheckpoints&&chance(0.9)?{checkpoints:{...chance(0.9)?{manifest:checkpoint({files:3,manifest:"m1",buckets:bucketsOf(chance(0.3)?[3,77]:[],pick(variants))})}:{},...chance(0.9)?{git:checkpoint({head:chance(0.9)?pick(["c1","c1","c2"]):null,indexTree:chance(0.85)?pick(["t1","t2"]):null})}:{},...view!==null&&chance(0.85)?{view:checkpoint({digest:"d1",buckets:bucketsOf(chance(0.3)?[5]:[],pick(variants)),pending:chance(0.3)?"0".repeat(63)+"8":"0".repeat(64)})}:{}}}:{},
   ...chance(0.1)?{legacy:true}:{},...chance(0.1)?{fallback:{guard:"code-fallback",source:pick(["snapshot","store"]),reason:"reason ".repeat(1+Math.floor(random()*40))}}:{},...chance(0.15)?{failures:[{kind:pick(["git-broken-unreadable","stage-observe-timeout","stage-wait","blob-wanted"]),count:1+Math.floor(random()*3),lastMs:wall-1000}]}:{}};
  if(chance(0.1))retirements[name]={version:1,originId:name,by:"o1",hlc:"x",wallMs:now,reason:"r",retired:chance(0.7)};
 }
 for(const name of names)if(chance(0.85)){const events=Array.from({length:Math.floor(random()*6)},()=>({end:{segment:1,bytes:100+Math.floor(random()*8)*100},path:pick(paths),ms:now-Math.floor(random()*100_000)})).sort((a,b)=>a.end.bytes-b.end.bytes);windows[name]={from:{segment:0,bytes:0},to:{segment:1,bytes:heads[name]!.bytes},events};}
 const registered=chance(0.5)?["ghost",...names.filter(()=>chance(0.3))]:[];
 const report=judgeFleetV1({now,heads,attestations,retirements,windows,registered} as never);
 return {now,heads,attestations,retirements,windows,registered,expected:{ok:report.ok,rows:report.rows.map(row=>({originId:row.originId,verdict:row.verdict,differs:row.differs})),differing:report.differing,warnings:report.warnings}};
};
const cases=Array.from({length:Number(process.argv[4]??400)},scenario);
const kinds=new Set(cases.flatMap(row=>[...row.expected.rows.map(item=>item.verdict),...row.expected.warnings.map(item=>"w:"+item.kind),...row.expected.differing.map(item=>"d:"+item.field)]));
writeFileSync(process.argv[2]!,JSON.stringify({version:1,cases})+"\n");
console.log("cases",cases.length,[...kinds]);
