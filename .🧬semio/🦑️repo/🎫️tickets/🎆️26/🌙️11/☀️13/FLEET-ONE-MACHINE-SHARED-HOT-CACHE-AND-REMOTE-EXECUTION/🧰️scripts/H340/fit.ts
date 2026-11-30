import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
const [root,view,telemetry,out]=process.argv.slice(2) as [string,string,string,string];
const {limitsClassOfV1,limitsFitV1}=await import(`${view}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔮️predict/🟦️.ts`);
const toml=(text:string):any=>(globalThis as any).Bun.TOML.parse(text);
const manifests=spawnSync("git",["ls-files","--","*Cargo.toml"],{cwd:root,encoding:"utf8",maxBuffer:1<<26}).stdout.split("\n").filter(Boolean);
const dependencies=new Map<string,number>();
for(const manifest of manifests){try{const parsed=toml(readFileSync(`${root}/${manifest}`,"utf8")),name=parsed.package?.name;if(typeof name==="string")dependencies.set(name.replace(/-/gu,"_"),Object.keys(parsed.dependencies??{}).length+Object.keys(parsed["build-dependencies"]??{}).length);}catch{}}
const newest=new Map<string,{atMs:number;lines:number;megabytes:number;unit:string;targetClass:string}>();
for(const line of readFileSync(telemetry,"utf8").split("\n")){
 if(!line)continue;
 let row:any;try{row=JSON.parse(line);}catch{continue;}
 const [head,target,,types]=String(row.key).split("|"),unit=head!.split("@")[1]!,key=`${unit}|${target}|${types}`,before=newest.get(key);
 if(typeof row.lines!=="number"||row.lines<=0)continue;
 if(before===undefined||row.atMs>=before.atMs)newest.set(key,{atMs:row.atMs,lines:row.lines,megabytes:Math.round(row.peakRssBytes/1048576),unit,targetClass:limitsClassOfV1(target!)});
}
const result:Record<string,unknown>={};let rows=0;
for(const targetClass of ["host","wasm32"]){
 const points=[...newest.values()].filter(row=>row.targetClass===targetClass&&dependencies.has(row.unit)).map(row=>({kloc:row.lines/1000,dependencies:dependencies.get(row.unit)!,megabytes:row.megabytes}));
 rows+=points.length;result[targetClass]=limitsFitV1(points);console.error(targetClass,points.length,JSON.stringify(result[targetClass]));
 if(out)Bun.write(`${out}.${targetClass}.json`,JSON.stringify(points));
}
console.log(JSON.stringify({classes:result,rows}));
