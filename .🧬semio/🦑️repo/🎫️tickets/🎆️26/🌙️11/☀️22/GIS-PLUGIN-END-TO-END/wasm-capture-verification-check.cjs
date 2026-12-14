const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const {stripTypeScriptTypes}=require('node:module');
const source=fs.readFileSync('🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts','utf8');
const from=source.indexOf('export function stageVerifiedArtifactsV1('),end=source.indexOf('type ArtifactPublicationWritersV1',from),owned=source.indexOf('export function stageOwnedArtifactsV1('),ownedEnd=source.indexOf('/** 📍️ Recognises',owned),helper=source.indexOf('function requireVerifiedArtifactCaptureV1(');
const helperEnd=helper<0?helper:source.indexOf('/**',helper);
const snippets=(helper<0?'':source.slice(helper,helperEnd))+source.slice(from,end)+source.slice(owned,ownedEnd);
const code=stripTypeScriptTypes(snippets,{mode:'transform'}).replace(/^export /gm,'');
let destination='previous',staged=[],wait;
const deps={resolve:path.resolve,readAcceptedPhysicalCleanupV1:()=>({kind:'artifact-scratch',resource:'artifact:'+path.resolve('/owned')}),requireAcceptedPhysicalCleanupControlV1:()=>{},artifactCaptureEntriesV1:()=>staged,executeArtifactPublicationV1:async()=>{destination='published';},withArtifactSourceCaptureV1:async(_path,_files,_options,body)=>{if(wait)await wait;return body({});}};
const {verified,ownedStage}=new Function(...Object.keys(deps),code+';return {verified:stageVerifiedArtifactsV1,ownedStage:stageOwnedArtifactsV1};')(...Object.values(deps));
const good='a'.repeat(64),bad='b'.repeat(64),opts={control:{},cleanup:{}};
(async()=>{
 const fixture=JSON.parse(fs.readFileSync('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🧪️tests/verified-capture.json','utf8')),cases=[['changed',[{name:'a',sha256:bad}],new Map([['a',good]])],['missing',[{name:'a',sha256:good}],new Map([['a',good],['b',good]])],['extra',[{name:'a',sha256:good},{name:'b',sha256:good}],new Map([['a',good]])]];
 assert.deepEqual(cases.map(row=>row[0]),fixture.cases);
 for(const [label,rows,expected] of cases){
  staged=rows;destination='previous';await assert.rejects(ownedStage('/owned','owner',new Map(),{...opts,expectedDigests:expected}),undefined,label);assert.equal(destination,'previous');
  await assert.rejects(verified('/owned','owner',new Map(),expected,opts));assert.equal(destination,'previous');
 }
 staged=[{name:'a',sha256:good}];destination='previous';const expected=new Map([['a',good]]);let release;wait=new Promise(done=>{release=done;});const pending=ownedStage('/owned','owner',new Map(),{...opts,expectedDigests:expected});expected.set('a',bad);release();await pending;wait=undefined;assert.equal(destination,'published');
 console.log('verified captured publication checks passed');
})().catch(error=>{console.error(error);process.exitCode=1;});
