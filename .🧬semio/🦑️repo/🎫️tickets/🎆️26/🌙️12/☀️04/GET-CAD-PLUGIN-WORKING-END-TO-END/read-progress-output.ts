import {readFileSync,readdirSync} from 'node:fs'; import {join} from 'node:path';
const root='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🛰️plan';
for(const name of ['🟦️.ts','🎯️per-target/🟦️.ts']){let a=readFileSync(join(root,name),'utf8').split('\n');console.log(name,a.map((s,i)=>`${i+1} ${s}`).filter((_,i)=>name==='🟦️.ts'?i<30||i>=140&&i<176:i>=55&&i<85).join('\n'))};
function walk(p:string,d=0){if(d>4)return;for(const x of readdirSync(p,{withFileTypes:true})){const f=join(p,x.name);if(x.isDirectory())walk(f,d+1);else if(/\.(ts|json)$/.test(x.name)&&/🧪️tests/.test(f))console.log('TEST',f)}}walk(root);
