import {readFileSync} from "node:fs";
import {dirname} from "node:path";
const start=process.argv[2];const t=new Bun.Transpiler({loader:"ts"}),tsx=new Bun.Transpiler({loader:"tsx"});
const parent=new Map<string,string>([[start,""]]);const q=[start];let n=0;const hits:string[]=[];
while(q.length){const f=q.shift()!;n++;let src:string;try{src=readFileSync(f,"utf8").replace(/^#!.*\n/,"");}catch{continue;}
 if(/puzzle-wasm|semio_puzzle/.test(src)||/🤖️generated|\/pkg\//.test(f))hits.push(f);
 let imps:{path:string}[];try{imps=(f.endsWith("x")?tsx:t).scanImports(src);}catch{continue;}
 for(const i of imps){if(i.path.startsWith("node:")||i.path.startsWith("bun:"))continue;let r:string;try{r=Bun.resolveSync(i.path,dirname(f));}catch{continue;}if(r.includes("/node_modules/")||r.includes("/.cache/")||parent.has(r))continue;parent.set(r,f);q.push(r);}}
console.log("files",n);
for(const h of hits){const c=[];for(let x=h;x;x=parent.get(x)!)c.push(x);console.log("HIT chain:\n "+c.reverse().join("\n -> "));}
