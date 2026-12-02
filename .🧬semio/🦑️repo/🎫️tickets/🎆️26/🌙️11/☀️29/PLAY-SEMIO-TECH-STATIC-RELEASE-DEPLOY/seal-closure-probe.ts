/** 🔭 Walks the unit-cache wrapper's seal closure like `captureV1` (static imports and quoted file literals), without its limits, and prints the totals and the largest contributors. */
import {existsSync,readFileSync} from "node:fs";
import {dirname,extname,resolve} from "node:path";
const entry=resolve(process.argv[2]!);
const loaders=new Set([".ts",".mts",".cts",".tsx",".js",".mjs",".cjs",".jsx"]);
const staticImports=/(?:^|[;{}\n])[ \t]*(?:import(?![ \t]+type[ \t{*])(?:[^"';]*?[ \t}*]from)?|export(?![ \t]+type[ \t{*])[ \t]*(?:\*(?:[ \t]+as[ \t]+[\w$]+)?|\{[^}"';]*\})[ \t]*from)[ \t]*(["'])(\.{1,2}\/[^"'\n]+)\1/gu;
const fileLiterals=/(["'])(\.{1,2}\/[^"'\\\r\n]+\.(?:[cm]?[jt]sx?|json))\1/gu;
const files=new Map<string,number>(),pending=[entry];
while(pending.length){const path=pending.pop()!;if(files.has(path)||!existsSync(path))continue;const data=readFileSync(path);files.set(path,data.length);if(!loaders.has(extname(path)))continue;const text=data.toString("utf8");for(const m of text.matchAll(staticImports))pending.push(resolve(dirname(path),m[2]!));for(const m of text.matchAll(fileLiterals)){const t=resolve(dirname(path),m[2]!);if(!/\.d\.[cm]?ts$/u.test(t)&&existsSync(t))pending.push(t);}}
const total=[...files.values()].reduce((a,b)=>a+b,0);
console.log(`files ${files.size} bytes ${total}`);
for(const [p,b] of [...files].sort((a,b)=>b[1]-a[1]).slice(0,12))console.log(b,p.replace(process.cwd(),""));
const byDir=new Map<string,number>();for(const p of files.keys()){const k=p.replace(process.cwd(),"").split("/").slice(0,6).join("/");byDir.set(k,(byDir.get(k)??0)+1);}
for(const [d,n] of [...byDir].sort((a,b)=>b[1]-a[1]).slice(0,10))console.log(n,d);
