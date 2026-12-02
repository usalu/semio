/** 🧭 Prints the shortest import chain from the unit-cache wrapper entry to each target substring, walking the closure like `captureV1`. */
import {existsSync,readFileSync} from "node:fs";
import {dirname,extname,resolve} from "node:path";
const [entryArg,...targets]=process.argv.slice(2);const entry=resolve(entryArg!);
const loaders=new Set([".ts",".mts",".cts",".tsx",".js",".mjs",".cjs",".jsx"]);
const staticImports=/(?:^|[;{}\n])[ \t]*(?:import(?![ \t]+type[ \t{*])(?:[^"';]*?[ \t}*]from)?|export(?![ \t]+type[ \t{*])[ \t]*(?:\*(?:[ \t]+as[ \t]+[\w$]+)?|\{[^}"';]*\})[ \t]*from)[ \t]*(["'])(\.{1,2}\/[^"'\n]+)\1/gu;
const fileLiterals=/(["'])(\.{1,2}\/[^"'\\\r\n]+\.(?:[cm]?[jt]sx?|json))\1/gu;
const parent=new Map<string,string|null>([[entry,null]]),queue=[entry];
while(queue.length){const path=queue.shift()!;if(!existsSync(path)||!loaders.has(extname(path)))continue;const text=readFileSync(path,"utf8");const next=[...[...text.matchAll(staticImports)].map(m=>resolve(dirname(path),m[2]!)),...[...text.matchAll(fileLiterals)].map(m=>resolve(dirname(path),m[2]!)).filter(t=>!/\.d\.[cm]?ts$/u.test(t)&&existsSync(t))];for(const n of next)if(!parent.has(n)){parent.set(n,path);queue.push(n);}}
const short=(p:string)=>p.replace(process.cwd()+"/","");
for(const target of targets){const hit=[...parent.keys()].find(p=>p.includes(target));if(!hit){console.log("no",target);continue;}const chain:string[]=[];for(let at:string|null=hit;at;at=parent.get(at)??null)chain.unshift(short(at));console.log("== "+target+"\n  "+chain.join("\n  "));}
