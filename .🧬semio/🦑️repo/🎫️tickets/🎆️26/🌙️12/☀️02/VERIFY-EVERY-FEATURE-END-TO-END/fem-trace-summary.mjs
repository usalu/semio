import {readFileSync} from 'node:fs';
const root=JSON.parse(readFileSync(process.argv[2],'utf8'));
for(const actor of root.calls??[]){const calls=actor.calls??[];const count={};for(const c of calls){const key=`${c.side}:${c.interface}.${c.function}`;count[key]=(count[key]??0)+1;}console.log(JSON.stringify({actor:actor.actorId,hash:actor.wasmSha256,truncated:actor.truncated,length:calls.length,last:calls.at(-1),counts:count}));}
