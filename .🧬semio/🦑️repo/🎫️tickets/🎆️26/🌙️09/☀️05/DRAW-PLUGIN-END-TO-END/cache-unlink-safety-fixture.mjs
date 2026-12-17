import {mkdtemp,mkdir,symlink,chmod,lstat,unlink,rm} from 'node:fs/promises';
import {join,resolve} from 'node:path';
import assert from 'node:assert/strict';
const source=await Bun.file(process.argv[2]).text();
const start=source.indexOf('async function unlinkPath('),end=source.indexOf('/** 🗑️ Removes one tree',start);assert.ok(start>=0&&end>start);
const js=new Bun.Transpiler({loader:'ts'}).transformSync(source.slice(start,end));
function make(unlinkPort,chmodPort){return new Function('unlink','chmod',js+';return unlinkPath')(unlinkPort,chmodPort)}
const tmp=await mkdtemp(join(resolve(process.argv[3]),'unlink-fixture-'));let parent=join(tmp,'parent'),outside=join(tmp,'outside'),link=join(parent,'link');
try{
 await mkdir(parent);await mkdir(outside, {mode:0o700});await symlink(outside,link,'dir');await chmod(parent,0o555);
 const before=(await lstat(outside)).mode&0o777;let code='';try{await make(unlink,chmod)(link)}catch(e){code=e.code}
 const after=(await lstat(outside)).mode&0o777;console.log(JSON.stringify({kind:'posix-link-parent-denied',before:before.toString(8),after:after.toString(8),unlinkError:code}));
 assert.equal(code,'EACCES');assert.equal(after,before,'unlink must not chmod an external symlink target');
 await chmod(parent,0o755);await make(unlink,chmod)(link);assert.equal((await lstat(outside)).mode&0o777,before);
 await make(unlink,chmod)(link);
 let calls=[];let denied=Object.assign(new Error('denied'),{code:'EPERM'});let failed=make(async()=>{calls.push('unlink');throw denied},async()=>calls.push('chmod'));await assert.rejects(failed('ignored'),e=>e===denied);assert.deepEqual(calls,['unlink','unlink']);
 console.log(JSON.stringify({kind:'unlink-error-contract',passed:true}));
}finally{await chmod(parent,0o755).catch(()=>{});await chmod(outside,0o700).catch(()=>{});await rm(tmp,{recursive:true,force:true})}
