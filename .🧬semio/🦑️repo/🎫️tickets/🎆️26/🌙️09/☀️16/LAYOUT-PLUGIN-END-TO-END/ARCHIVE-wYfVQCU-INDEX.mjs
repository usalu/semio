import {createReadStream,constants} from 'node:fs';
import {lstat,readdir,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {createHash} from 'node:crypto';
const source='/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wYfVQCU/cs',out=join(process.cwd(),'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/wYfVQCU-cs-index.json');
const names=(await readdir(source)).sort();if(names.length!==6555)throw Error('witness count changed');let bytes=0;const rows=[];
for(const name of names){if(!/^[a-f0-9]{64}$/.test(name))throw Error('invalid witness name');const p=join(source,name),s=await lstat(p,{bigint:true});if(!s.isFile()||s.isSymbolicLink()||s.nlink!==1n)throw Error('single-link witness required');const h=createHash('sha256');for await(const chunk of createReadStream(p,{flags:constants.O_RDONLY|constants.O_NOFOLLOW}))h.update(chunk);if(h.digest('hex')!==name)throw Error('witness digest mismatch');const stamp=[s.dev,s.ino,s.size,s.mtimeNs,s.ctimeNs].join(':');const after=await lstat(p,{bigint:true});if([after.dev,after.ino,after.size,after.mtimeNs,after.ctimeNs].join(':')!==stamp)throw Error('witness changed');bytes+=Number(s.size);rows.push({name,bytes:Number(s.size),stamp});}
if(bytes!==68868923)throw Error('witness size changed');await writeFile(out,JSON.stringify({version:1,source,rows})+'\n',{flag:'wx'});console.log(JSON.stringify({files:rows.length,bytes,index:out}));
