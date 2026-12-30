import {spawn} from 'node:child_process';
import {lstat,realpath,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {readStaticRelease} from './static-release-authority.mjs';
import {digest,file,sourceIdentity,recoveryContext,same} from './browser-recovery-core.mjs';
import {watcherPlan,selectedGroup} from './browser-recovery-plan.mjs';
const [release,site,prefix,name,option,...extra]=process.argv.slice(2);
if(!/^[a-z][a-z0-9-]{0,40}$/.test(release??'')||!/^[a-z][a-z0-9-]{0,14}$/.test(site??'')||!/^[a-z][a-z0-9-]{0,16}$/.test(prefix??'')||!/^[a-z][a-z0-9-]*$/.test(name??'')||option&&option!=='--execute'||extra.length)throw Error('Usage: browser-recovery-producer.mjs <release> <site> <fresh-prefix> <group> [--execute]');
const root=fileURLToPath(new URL('.',import.meta.url)),generated=join(root,'🗑️generated'),w=watcherPlan(root,release,site,prefix),{group,selection,contract,hash}=selectedGroup(w,name);
if(!option){console.log(JSON.stringify({release,site,prefix,name,run:selection.run,planSha256:hash,action:'plan-only'},null,2));process.exit(0)}
if(!(await lstat(generated)).isDirectory()||await realpath(generated)!==generated)throw Error('nonphysical generated root');const paths={site:join(generated,site),capture:join(generated,release+'.json'),proof:join(generated,release+'-coreproof.json'),seal:join(generated,release+'-site-seal.json')};if(await realpath(paths.site)!==paths.site)throw Error('nonphysical site');const identity=await readStaticRelease(paths),source=await sourceIdentity(root),groupDir=join(generated,selection.run),startPath=join(generated,selection.run+'-recovery-start.json'),endPath=join(generated,selection.run+'-recovery-end.json');
for(const p of [groupDir,startPath,endPath]){try{await lstat(p);throw Error('output exists')}catch(e){if(e.code!=='ENOENT')throw e}}
const context=await recoveryContext();
const start={schema:'semio.pdf.browser-recovery-start/v1',groupDir,plan:contract,command:['repo',...group.args],planSha256:hash,sourceSha256:source.sha256,sourceCustodySha256:source.custodySha256,sourceFiles:source.files,siteSha256:identity.sha256,captureSha256:identity.captureSha256,componentSha256:identity.component,context,startedAt:new Date().toISOString()};const startBytes=Buffer.from(JSON.stringify(start,null,2)+'\n');await writeFile(startPath,startBytes,{flag:'wx'});
const code=await new Promise((ok,fail)=>{const child=spawn('repo',group.args,{stdio:'inherit'});child.once('error',fail);child.once('exit',(c,s)=>s?fail(Error('interrupted '+s)):ok(c))});
const current=await readStaticRelease(paths),after=await sourceIdentity(root);if(!same(identity,current)||source.sha256!==after.sha256||source.custodySha256!==after.custodySha256||!same(context,await recoveryContext()))throw Error('candidate or acceptance sources changed');
const resultBytes=await file(join(groupDir,'results.json'));const end={schema:'semio.pdf.browser-recovery-end/v1',startSha256:digest(startBytes),sourceSha256:after.sha256,sourceCustodySha256:after.custodySha256,resultsSha256:digest(resultBytes),exitCode:code,context,finishedAt:new Date().toISOString()};await writeFile(endPath,JSON.stringify(end,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({group:name,run:selection.run,exitCode:code,start:startPath,end:endPath},null,2));if(code!==0)process.exitCode=1;
