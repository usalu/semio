import {createReadStream,createWriteStream,constants} from 'node:fs';
import {lstat,mkdir,readdir,readFile,unlink,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {createHash} from 'node:crypto';
import {createGzip,createGunzip} from 'node:zlib';
import {Transform} from 'node:stream';
import {pipeline} from 'node:stream/promises';
const base='/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs',out=join(process.cwd(),'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/settled-run-logs-20261220');
const stamp=s=>[s.dev,s.ino,s.size,s.mtimeNs,s.ctimeNs].join(':');
const inspect=async p=>{const s=await lstat(p,{bigint:true});if(!s.isFile()||s.isSymbolicLink()||s.nlink!==1n)throw Error('single-link regular file required: '+p);return s};
const hash=async stream=>{const h=createHash('sha256');for await(const chunk of stream)h.update(chunk);return h.digest('hex')};
const rows=[];async function enumerate(run,dir,sub){for(const e of await readdir(join(dir,sub),{withFileTypes:true})){const rel=sub+'/'+e.name,p=join(dir,rel);if(e.isDirectory())await enumerate(run,dir,rel);else{const s=await inspect(p);rows.push({run,rel,path:p,stamp:stamp(s),bytes:Number(s.size)})}}}
for(const run of ['wcPmQb5','w3bZF8C','wNdy6G2'])for(const sub of ['l','r'])await enumerate(run,join(base,run),sub);
if(rows.length!==16||rows.reduce((n,r)=>n+r.bytes,0)!==166267087)throw Error('inventory changed');await mkdir(out);
for(const [i,row] of rows.entries()){const file=String(i).padStart(3,'0')+'.gz',digest=createHash('sha256');const tap=new Transform({transform(chunk,encoding,done){digest.update(chunk);done(null,chunk)}});await pipeline(createReadStream(row.path,{flags:constants.O_RDONLY|constants.O_NOFOLLOW}),tap,createGzip({level:6}),createWriteStream(join(out,file),{flags:'wx'}));row.sha256=digest.digest('hex');row.file=file;if(stamp(await inspect(row.path))!==row.stamp)throw Error('source changed during archive');if(await hash(createReadStream(join(out,file)).pipe(createGunzip()))!==row.sha256)throw Error('archive content mismatch');}
for(const row of rows){if(stamp(await inspect(row.path))!==row.stamp||await hash(createReadStream(row.path,{flags:constants.O_RDONLY|constants.O_NOFOLLOW}))!==row.sha256)throw Error('source changed before removal');}
const manifest=JSON.stringify({version:1,rows:rows.map(({run,rel,bytes,sha256,file})=>({run,rel,bytes,sha256,file}))},null,2)+'\n';await writeFile(join(out,'manifest.json'),manifest,{flag:'wx'});if(await readFile(join(out,'manifest.json'),'utf8')!==manifest)throw Error('archive index mismatch');
for(const row of rows){if(stamp(await inspect(row.path))!==row.stamp)throw Error('source changed immediately before removal');await unlink(row.path)}
console.log(JSON.stringify({archived:rows.length,sourceBytes:rows.reduce((n,r)=>n+r.bytes,0),archive:out}));
