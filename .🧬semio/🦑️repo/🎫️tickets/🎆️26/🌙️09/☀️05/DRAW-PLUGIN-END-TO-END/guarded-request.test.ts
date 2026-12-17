import {plugin} from 'bun';
import {test,expect} from 'bun:test';
import {spawnSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {tmpdir} from 'node:os';
import Ajv from 'ajv';
import cases from './guarded-request-cases.json';
const script=join(import.meta.dir,'guarded-request-patch.py'), product=resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth');
const generate=(flag:string)=>{const r=spawnSync('python3',[script,flag],{encoding:'utf8'});if(r.status!==0)throw Error(r.stderr);return r.stdout;};
const schema=JSON.parse(generate('--schema'));
plugin({name:'guarded-request-stage',setup(build){
 build.onLoad({filter:/📨️playground-request\/🟦️\.ts$/u},()=>({contents:generate('--parser'),loader:'ts'}));
 build.onLoad({filter:/🌱️birth\/🧬️schema\/🔣️\.json$/u},()=>({contents:'export default '+JSON.stringify(schema),loader:'js'}));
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
