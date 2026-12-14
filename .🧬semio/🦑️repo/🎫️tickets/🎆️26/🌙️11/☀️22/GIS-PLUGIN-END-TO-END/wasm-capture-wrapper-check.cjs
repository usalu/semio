const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const {stripTypeScriptTypes}=require('node:module');
const file='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️.ts',source=fs.readFileSync(file,'utf8');
const start=source.indexOf('export function stageRepositoryArtifacts('),code=stripTypeScriptTypes(source.slice(start),{mode:'transform'}).replace(/^export /gm,'');
let forwarded,proceed;const ready=new Promise(done=>{proceed=done;});
const scope={writing:false,control:{signal:new AbortController().signal},pending:[],directory:'/repo/products/out',options:{workspace:'/repo',storage:{recheck:async()=>{}},onWait:undefined}};
const deps={requireDestination:()=>scope,limits:{definitions:{Protocol:{const:{maximumFiles:100,maximumOutputBytes:1000,maximumManifestBytes:10000}}}},isAbsolute:path.isAbsolute,join:path.join,dirname:path.dirname,resolve:path.resolve,relative:path.relative,sep:path.sep,lstatSync:()=>({isSymbolicLink:()=>false,isFile:()=>true,nlink:1,size:1}),requireRecomputableStatePathV1:()=>{},repositoryCachePartitionRootDataV1:()=>'/repo/products',withIssuedResourceOperationV1:(_,body)=>body(),withAcceptedPhysicalCleanupV1:async(_,__,body)=>{await ready;return body({},scope.control);},stageOwnedArtifactsV1:async(_dir,_owner,_files,options)=>{forwarded=options;},machinePathV1:()=>'/leases',checkResourceLeaseControl:()=>{}};
const stage=new Function(...Object.keys(deps),code+';return stageRepositoryArtifacts;')(...Object.values(deps));
(async()=>{
 const digest='a'.repeat(64),expected=new Map([['file',digest]]),beforeCommit=async()=>{};
 const task=stage({},'owner',new Map([['file','/repo/products/source']]),{expectedDigests:expected,beforeCommit});expected.set('file','b'.repeat(64));proceed();await task;
 assert.deepEqual([...forwarded.expectedDigests],[['file',digest]]);assert.equal(typeof forwarded.beforeCommit,'function');assert.equal(scope.writing,false);
 assert.throws(()=>stage({},'owner',new Map([['file','/repo/products/source']]),{expectedDigests:new Map([['file','invalid']])}),/Canonical verified/);
 console.log('paid artifact wrapper forwards captured digest map');
})().catch(error=>{console.error(error);process.exitCode=1;});
