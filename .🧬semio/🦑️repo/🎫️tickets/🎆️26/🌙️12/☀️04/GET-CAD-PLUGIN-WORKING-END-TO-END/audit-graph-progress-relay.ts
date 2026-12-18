import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
const runs='.cache/f/runs';
const id=readdirSync(runs).find(x=>x.startsWith('20261217T104552')); console.log('run',id); if(id){const d=join(runs,id);console.log('files',readdirSync(d).map(x=>[x,statSync(join(d,x)).size]));for(const name of readdirSync(d).filter(x=>x.endsWith('.log'))){const file=join(d,name);if(statSync(file).size>2e6)continue;const lines=readFileSync(file,'utf8').split('\n');const counts=new Map<string,number>();for(const line of lines){if(line.length>40)counts.set(line,(counts.get(line)??0)+1)}console.log('duplicates',name,[...counts].filter(x=>x[1]>=3).sort((a,b)=>b[1]-a[1]).slice(0,6).map(([line,n])=>[n,line.slice(0,400)]))}}
const root='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build';
function walk(p:string,depth:number){ if(depth>16)return; let entries;try{entries=readdirSync(p,{withFileTypes:true})}catch{return} for(const e of entries){const f=join(p,e.name);if(e.isDirectory())walk(f,depth+1); else if(e.isFile()&&/\.(ts|mjs)$/.test(e.name)&&!f.includes('🧪️tests')){let s;try{s=readFileSync(f,'utf8')}catch{continue}if(!/requestPerTargetPlansV1/.test(s))continue;const lines=s.split('\n');for(let i=0;i<lines.length;i++)if(/requestPerTargetPlansV1|onProgress/.test(lines[i]))console.log(f+':'+(i+1)+' '+lines[i].slice(0,700))}}}
walk(root,0);
