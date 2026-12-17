import {plugin} from 'bun';
import {test,expect} from 'bun:test';
import {spawnSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {mkdtemp,rm} from 'node:fs/promises';
import ts from 'typescript';
import {join,resolve} from 'node:path';
import {tmpdir} from 'node:os';
import Ajv from 'ajv';
import cases from './guarded-request-cases.json';
const script=join(import.meta.dir,'guarded-request-patch.py'), product=resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth');
const generate=(flag:string)=>{const r=spawnSync('python3',[script,flag],{encoding:'utf8'});if(r.status!==0)throw Error(r.stderr);return r.stdout;};
const schema=JSON.parse(generate('--schema'));
const dispatchScript=join(import.meta.dir,'guarded-dispatch-patch.py');
const dispatch=(flag:string)=>{const r=spawnSync('python3',[dispatchScript,flag],{encoding:'utf8'});if(r.status!==0)throw Error(r.stderr);return r.stdout;};
plugin({name:'guarded-request-stage',setup(build){
 build.onLoad({filter:new RegExp('^'+RegExp.escape(join(product,'🟦️.ts'))+'$','u')},()=>({contents:dispatch('--birth'),loader:'ts'}));
 build.onLoad({filter:/📨️playground-request\/🟦️\.ts$/u},()=>({contents:generate('--parser'),loader:'ts'}));
 build.onLoad({filter:new RegExp('^'+RegExp.escape(join(product,'🧬️schema/🔣️.json'))+'$','u')},()=>({contents:'export default '+JSON.stringify(schema),loader:'js'}));
}});
const {rootDevPlaygroundRequestV1,requirePlaygroundRequestExecutableV1}=await import(join(product,'📨️playground-request/🟦️.ts'));
const thirdParty=new Ajv({strict:false}).compile(schema.$defs.PlaygroundRequest);
const hash='a'.repeat(64),stage=join(tmpdir(),'guarded-stage'),pin=['a','b','c'].map(x=>x.repeat(64)).join(':');
test('closed guarded request schema and actual parser agree with fixture',()=>{
 for(const row of cases){
  const argv=row.argv.map(word=>word.replaceAll('$STAGE',stage).replaceAll('$HASH',hash).replaceAll('$PIN',pin)),actual=rootDevPlaygroundRequestV1(argv);
  expect(Boolean(actual),row.id).toBe(row.valid);
  if(actual){expect(thirdParty(actual),row.id).toBe(true);expect(actual.guardedStage).toEqual({directory:stage,digest:hash});expect(actual.sourceCut).toBe(true);expect(actual.sourceCutDigest).toBeUndefined();expect(()=>requirePlaygroundRequestExecutableV1(actual)).toThrow('not yet available');}
 }
 const valid={variant:'draw',renderer:'react',profile:'prototype',sourceCut:true,guardedStage:{directory:stage,digest:hash}};
 for(const extra of [{freshLane:true},{sourceCutDigest:hash},{sourceCutComponent:'gis'},{publishedEmitter:pin},{serveExisting:true}])expect(thirdParty({...valid,...extra})).toBe(false);
 expect(thirdParty({...valid,guardedStage:{directory:stage,digest:hash,extra:true}})).toBe(false);
});
test('ordinary source cut remains executable',()=>{const request=rootDevPlaygroundRequestV1(['dev','playground','draw','react','prototype','--source-cut']);expect(request?.guardedStage).toBeUndefined();expect(()=>requirePlaygroundRequestExecutableV1(request)).not.toThrow();});


test('guarded Original issues only exact parent and projected child without live scans',async()=>{
 const root=await mkdtemp(join(tmpdir(),'issuer-'));
 try{
  const {rootDevPlaygroundFreshCapabilitiesV1}=await import(join(product,'🟦️.ts'));
  const argv=['dev','playground','draw','react','prototype','--guarded-stage',stage,'--guarded-stage-digest',hash,'--source-cut'];
  const capabilities=await rootDevPlaygroundFreshCapabilitiesV1(root,argv,{SEMIO_BUILD_MODE:'prototype'});assertPresent(capabilities);
  const child=['dev','playground','draw','react','prototype','--source-cut'];
  expect(capabilities.launches).toEqual([['repo',...argv],['repo',...child]]);
  expect(JSON.stringify(capabilities.launches[1])).not.toContain(stage);
  const routing=await import(resolve('🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts'));
  const {readOwnedBuildInvocationV1}=await import(resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts'));
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:'guarded-issuer-test',maximumElapsedMilliseconds:10000},capabilities,Date.now()),async invocation=>{
   expect(readOwnedBuildInvocationV1(root,invocation,argv).buildMode).toBe('prototype');
   expect(readOwnedBuildInvocationV1(root,invocation,child).buildMode).toBe('prototype');
   expect(()=>readOwnedBuildInvocationV1(root,invocation,[...child.slice(0,2),'other',...child.slice(3)])).toThrow();
  });
  await expect(rootDevPlaygroundFreshCapabilitiesV1(root,argv,{SEMIO_BUILD_MODE:'release'})).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true});}
});
function assertPresent(value:unknown):asserts value is {launches:string[][]}{if(!value)throw Error('Actual guarded issuer required');}

test('parent guard and prepared branch precede providers and all ordinary routes',()=>{
 const source=dispatch('--dev'),tree=ts.createSourceFile('dispatch.ts',source,ts.ScriptTarget.Latest,true),helper=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='requireGuardedPlaygroundParentV1');if(!helper)throw Error('Guarded parent guard required');
 const js=ts.transpileModule(helper.getText(tree).replace('export function','function')+';return requireGuardedPlaygroundParentV1;',{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const guard=new Function('resolve',js)(resolve);expect(()=>guard({guardedStage:{}},'/checkout','/checkout')).not.toThrow();expect(()=>guard({guardedStage:{}},'/foreign','/checkout')).toThrow();expect(()=>guard({},'/foreign','/checkout')).not.toThrow();
 const part=source.slice(source.indexOf('if (segments[0] === "playground")'),source.indexOf('if (segments[0] === "time-travel")'));
 expect(part.indexOf('requireGuardedPlaygroundParentV1(request')).toBeLessThan(part.indexOf('issueRepositoryScriptProvidersV1(process.env)'));
 expect(part.indexOf('if (request.guardedStage)')).toBeLessThan(part.indexOf('if (request.sourceCut)'));
 expect(part.indexOf('if (request.guardedStage)')).toBeLessThan(part.indexOf('rootReceivedPlaygroundV1'));
 expect(part).toContain('withPreparedPlaygroundCutChildV1(workspace, this.invocation, argv, control');
});
