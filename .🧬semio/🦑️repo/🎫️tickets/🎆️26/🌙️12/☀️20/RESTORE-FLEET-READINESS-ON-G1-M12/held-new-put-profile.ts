/** 🧭 Select new held puts with the actual shared boundary, without opening candidate contents. */
import {createHash} from 'node:crypto';
import {constants,closeSync,fstatSync,lstatSync,openSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
const {compileIgnoreV1,localOnlyPathV1,litterPathV1,refusePathV1,sharedV1}=await import(resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts'));
const ticket=import.meta.dir,obs=join(ticket,'🗑️generated','queue-custody-0937');
const hash=(b:Uint8Array)=>createHash('sha256').update(b).digest('hex');
function pinned(file:string,expected:string,max:number):Buffer {const before=lstatSync(file,{bigint:true});if(!before.isFile()||before.size>BigInt(max))throw Error('type or size');const fd=openSync(file,constants.O_RDONLY|constants.O_NOFOLLOW);try{const same=(v:typeof before)=>v.dev===before.dev&&v.ino===before.ino&&v.size===before.size&&v.mtimeNs===before.mtimeNs&&v.ctimeNs===before.ctimeNs;if(!same(fstatSync(fd,{bigint:true})))throw Error('open race');const b=readFileSync(fd);if(!same(fstatSync(fd,{bigint:true}))||!same(lstatSync(file,{bigint:true}))||hash(b)!==expected)throw Error('changed input');return b;}finally{closeSync(fd);}}
const index='a0678d9b43b83a00eba0799cd0db4b4f96d2516c581201dc51b85549846cff72',ignore='ef6daf1a8565e871375fd43d35560f8de26acccb4f89a551f2c56cab04f43fb0',input='bc1aed984dec81b06c3a678beeb04d026a8485b111c5f87ba049dbe1e56d01ca';
pinned(resolve('.git/index'),index,256*1024*1024);const rules=compileIgnoreV1(pinned(resolve('.gitignore'),ignore,1048576).toString('utf8'));
const rows=JSON.parse(pinned(join(obs,'queue-working-delta-1034.json'),input,1048576).toString('utf8')).filter((r:any)=>r.operation==='put'&&!r.alreadyDeferred);
if(rows.length!==1170||new Set(rows.map((r:any)=>r.path)).size!==1170)throw Error('scope');
const allowed=new Set(['🧰️framework','✏️s']);const profile=rows.map((r:any)=>{const path:string=r.path,parts=path.split('/');let status='candidate';if(!allowed.has(parts[0]))status='excluded-root';else if(parts.some(p=>['.git','.cache','.claude','.🧬semio'].includes(p.toLowerCase())||p.startsWith('._')))status='excluded-private';else if(localOnlyPathV1(path)||litterPathV1(path)||refusePathV1(path)!==undefined||!sharedV1(path,false,rules))status='boundary-excluded';return {path,status};});
pinned(resolve('.git/index'),index,256*1024*1024);pinned(resolve('.gitignore'),ignore,1048576);
const counts:Record<string,number>={};for(const r of profile)counts[r.status]=(counts[r.status]??0)+1;const data=JSON.stringify({version:1,input,index,ignore,rows:profile});writeFileSync(join(obs,'new-put-boundary-profile-1038.json'),data,{flag:'wx',mode:0o600});console.log(JSON.stringify({total:rows.length,counts,profileSha256:hash(Buffer.from(data)),indexStable:true,ignoreStable:true}));
