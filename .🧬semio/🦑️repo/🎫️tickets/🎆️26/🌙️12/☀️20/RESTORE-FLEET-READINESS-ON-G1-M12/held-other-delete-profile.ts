/** 🧭 Profile the remaining held deletes without opening any candidate path. */
import {createHash} from 'node:crypto';
import {closeSync,constants,fstatSync,lstatSync,openSync,readFileSync,writeFileSync} from 'node:fs';
import {homedir} from 'node:os';
import {join,resolve} from 'node:path';
const {compileIgnoreV1,localOnlyPathV1,litterPathV1,refusePathV1,sharedV1}=await import(resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts'));
const ticket=import.meta.dir,obs=join(ticket,'🗑️generated','queue-custody-0937');
const sha=(b:Uint8Array)=>createHash('sha256').update(b).digest('hex');
function pinned(file:string,digest:string,maximum:number){const before=lstatSync(file,{bigint:true});if(!before.isFile()||before.size>BigInt(maximum))throw Error('input');const data=readFileSync(file);if(sha(data)!==digest)throw Error('input digest');return data;}
const source=pinned(join(obs,'rows.jsonl'),'72f677fcc0869dd4b8f3dd9cab6494194ecb947120039029fe788293bf672846',20*1024*1024);
const protectedRaw=pinned(join(homedir(),'.local/share/semio/replica-recovery/g1-m12-20261227-working-overlaps-0947/held-overlap-protected-paths.json'),'50370a31cd071b95c9e4a98ab60a58df0a44f7f4f73bdb06881dbbd8649e56df',1024*1024);
const protectedPaths=JSON.parse(protectedRaw.toString()) as string[];if(protectedPaths.length!==906||new Set(protectedPaths).size!==906)throw Error('protected count');
const ignoreName=resolve('.gitignore'),named=lstatSync(ignoreName,{bigint:true});if(!named.isFile()||named.size>1048576n)throw Error('ignore file');const fd=openSync(ignoreName,constants.O_RDONLY|constants.O_NOFOLLOW);
let ignoreBytes:Buffer;try{const opened=fstatSync(fd,{bigint:true});const same=(x:typeof opened)=>x.dev===opened.dev&&x.ino===opened.ino&&x.size===opened.size&&x.mtimeNs===opened.mtimeNs&&x.ctimeNs===opened.ctimeNs;if(!same(named))throw Error('ignore open race');ignoreBytes=readFileSync(fd);if(!same(fstatSync(fd,{bigint:true}))||!same(lstatSync(ignoreName,{bigint:true})))throw Error('ignore race');}finally{closeSync(fd);}
const rules=compileIgnoreV1(ignoreBytes!.toString('utf8')),all=source.toString('utf8').trimEnd().split('\n').map(line=>JSON.parse(line)).filter(row=>JSON.stringify(row.operation)==='["delete"]');
const rows=all.filter(row=>!row.path.startsWith('🧰️framework/'));if(all.length!==550||rows.length!==427||new Set(rows.map(row=>row.path)).size!==427)throw Error('scope count');
const protectedFold=protectedPaths.map(p=>p.toLowerCase()),allowed=new Set(['✏️s','♻️mit-bestand','🏢️semio-tech']);
const result=rows.map(row=>{const p=row.path as string,fold=p.toLowerCase(),parts=p.split('/');let status='candidate';
 if(!allowed.has(parts[0]))status='excluded-root';
 else if(parts.some(part=>['.git','.cache','.claude'].includes(part.toLowerCase())||part.startsWith('._')))status='excluded-private';
 else if(protectedFold.some(q=>fold===q||fold.startsWith(q+'/')||q.startsWith(fold+'/')))status='protected';
 else if(localOnlyPathV1(p)||litterPathV1(p)||refusePathV1(p)!==undefined||!sharedV1(p,false,rules))status='boundary-excluded';
 return {path:p,status,register:row.localOperation??null};});
const counts:Record<string,number>={};for(const row of result)counts[row.status]=(counts[row.status]??0)+1;
const profile={version:1,rowsSha256:sha(source),protectedSha256:sha(protectedRaw),ignoreSha256:sha(ignoreBytes!),rows:result};
const output=join(obs,'other-delete-profile-1022.json');writeFileSync(output,JSON.stringify(profile),{flag:'wx',mode:0o600});
console.log(JSON.stringify({total:result.length,counts,ignoreSha256:profile.ignoreSha256,output}));
