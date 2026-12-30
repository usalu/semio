import {test} from 'node:test';
import {createRequire} from 'node:module';
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {mkdtemp,mkdir,writeFile,rm,symlink} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest,inspectGroup,validSelection} from './browser-recovery-core.mjs';
const generated=fileURLToPath(new URL('./🗑️generated/',import.meta.url));
test('complete selection rejects collisions and missing or unsafe sources',()=>{const groups=['boot','save'];assert.equal(validSelection(groups,[{group:'boot',prefix:'first'},{group:'save',prefix:'retry'}]),true);for(const v of [[{group:'boot',prefix:'first'}],[{group:'boot',prefix:'a'},{group:'boot',prefix:'b'}],[{group:'boot',prefix:'../x'},{group:'save',prefix:'b'}],[{group:'boot',prefix:'a'},{group:'other',prefix:'b'}]])assert.equal(validSelection(groups,v),false)});
test('actual group evidence and pre/post witness bind source, plan and physical custody',async()=>{
 const root=await mkdtemp(join(generated,'recovery-test-')),groupDir=join(root,'prefix-boot'),jobDir=join(groupDir,'job'),startPath=join(root,'start.json'),endPath=join(root,'end.json');await mkdir(jobDir,{recursive:true});
 const H=n=>n.repeat(64),identity={sha256:H('a'),captureSha256:H('b'),component:H('c')},plan={name:'boot',jobs:[{name:'job'}]},planHash=digest(JSON.stringify(plan)),expectedCommand=['repo','run'],sourceFiles=[['script.ts',4,digest('test')]],sourceHash=digest(JSON.stringify(sourceFiles)),site='/candidate',expectedJobs=[{name:'job',script:'pdf-pane-journey.ts',args:[],env:{}}],context={node:'v1',platform:'test',arch:'test',nodeBinary:{path:'/node',sha256:H('f')},python:null,firefox:null,playwrightBrowsers:null},body=JSON.stringify([{step:'neutral',pass:true}]);
 const start={schema:'semio.pdf.browser-recovery-start/v1',groupDir,plan,command:expectedCommand,planSha256:planHash,sourceSha256:sourceHash,sourceCustodySha256:H('1'),sourceFiles,siteSha256:identity.sha256,captureSha256:identity.captureSha256,componentSha256:identity.component,context,startedAt:'2026-01-01T00:00:00.000Z'},startBytes=Buffer.from(JSON.stringify(start)),report={site,siteIdentity:identity,interrupted:false,results:[{name:'job',exitCode:0,evidenceSha256:digest(body)}]},resultBytes=Buffer.from(JSON.stringify(report)),end={schema:'semio.pdf.browser-recovery-end/v1',startSha256:digest(startBytes),sourceSha256:sourceHash,sourceCustodySha256:H('1'),resultsSha256:digest(resultBytes),exitCode:0,context,finishedAt:'2026-01-01T00:00:01.000Z'},args={groupDir,site,identity,expectedJobs,expectedCommand,planHash,sourceHash,startPath,endPath};
 try{const Ajv=createRequire(import.meta.url)('ajv'),validate=new Ajv().compile(JSON.parse(readFileSync(new URL('./browser-recovery.schema.json',import.meta.url),'utf8')));assert.equal(validate(start),true);assert.equal(validate(end),true);assert.equal(validate({...start,planSha256:'bad'}),false);await writeFile(join(jobDir,'journey.json'),body);await writeFile(join(groupDir,'results.json'),resultBytes);await writeFile(startPath,startBytes);await writeFile(endPath,JSON.stringify(end));assert.equal((await inspectGroup(args)).resultsSha256,digest(resultBytes));
  await assert.rejects(inspectGroup({...args,planHash:H('f')}));await assert.rejects(inspectGroup({...args,sourceHash:H('f')}));await assert.rejects(inspectGroup({...args,identity:{...identity,captureSha256:H('f')}}));
  await writeFile(join(jobDir,'journey.json'),JSON.stringify([{step:'neutral',pass:false}]));await assert.rejects(inspectGroup(args));await writeFile(join(jobDir,'journey.json'),body);
  await writeFile(endPath,JSON.stringify({...end,exitCode:1}));await assert.rejects(inspectGroup(args));await writeFile(endPath,JSON.stringify(end));
  await writeFile(endPath,JSON.stringify({...end,sourceCustodySha256:H('2')}));await assert.rejects(inspectGroup(args));await writeFile(endPath,JSON.stringify(end));
  const forged=Buffer.from(JSON.stringify({...start,command:['repo','other']}));await writeFile(startPath,forged);await writeFile(endPath,JSON.stringify({...end,startSha256:digest(forged)}));await assert.rejects(inspectGroup(args));await writeFile(startPath,startBytes);await writeFile(endPath,JSON.stringify(end));
  await rm(join(jobDir,'journey.json'));await symlink(startPath,join(jobDir,'journey.json'));await assert.rejects(inspectGroup(args));
 }finally{await rm(root,{recursive:true,force:true})}
});
