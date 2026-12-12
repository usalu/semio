import {expect,test} from 'bun:test';
import {readFileSync} from 'node:fs';
import {EventEmitter} from 'node:events';
import {PassThrough} from 'node:stream';
import {createInterface} from 'node:readline';
import {compactResultCaptureV1,compactResultOutcomeV1,COMPACT_RESULT_ENV_V1,COMPACT_RESULT_PREFIX_V1} from './compact-result-contract.ts';

const real='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts';
const diff=readFileSync(new URL('./compact-integration.patch',import.meta.url),'utf8').split('\n');
function patched(path:string){let source=readFileSync(path,'utf8');let at=diff.indexOf('--- a/'+path);expect(at).toBeGreaterThan(-1);at+=2;while(at<diff.length&&!diff[at]!.startsWith('--- ')){if(!diff[at]!.startsWith('@@ ')){at++;continue;}at++;const old:string[]=[],next:string[]=[];while(at<diff.length&&!diff[at]!.startsWith('@@ ')&&!diff[at]!.startsWith('--- ')){const line=diff[at++]!;if(line.startsWith(' ')){old.push(line.slice(1));next.push(line.slice(1));}else if(line.startsWith('-'))old.push(line.slice(1));else if(line.startsWith('+'))next.push(line.slice(1));else if(line==='')break;}const before=old.join('\n'),after=next.join('\n');expect(source.split(before).length).toBe(2);source=source.replace(before,after);}return source;}

test('staged real port consumes only one bounded stdout result from its owned child',async()=>{
 const source=patched(real),start=source.indexOf('export function runDiskWatermarkReclaimV1'),end=source.indexOf('\n/** ',start),code=new Bun.Transpiler({loader:'ts'}).transformSync(source.slice(start,end)).replace('export function','function');
 for(const mode of ['valid','stderr','duplicate','malformed'] as const){
  const progress:string[]=[];let passed:Record<string,string>|undefined;
  const spawn=(_command:string,_args:string[],options:{env:Record<string,string>})=>{passed=options.env;const child=Object.assign(new EventEmitter(),{pid:42,stdout:new PassThrough(),stderr:new PassThrough()});queueMicrotask(()=>{const nonce=options.env[COMPACT_RESULT_ENV_V1],record=COMPACT_RESULT_PREFIX_V1+JSON.stringify({version:1,kind:'semio.cache.idle-compaction-result',nonce,entries:[{image:'rust',scope:'image',result:'busy'}]});child.stdout.write('progress\n');if(mode==='valid'||mode==='duplicate')child.stdout.write(record+'\n');if(mode==='duplicate')child.stdout.write(record+'\n');if(mode==='stderr')child.stderr.write(record+'\n');if(mode==='malformed')child.stdout.write(COMPACT_RESULT_PREFIX_V1+'{bad}\n');child.stdout.end();child.stderr.end();setImmediate(()=>child.emit('close',0,null));});return child;};
  const run=new Function('spawn','bootstrapRepoCommandV1','graphCollectorEnvironmentV1','recoverySchema','randomBytes','compactResultCaptureV1','COMPACT_RESULT_ENV_V1','createInterface','setPriority',code+';return runDiskWatermarkReclaimV1')(spawn,(_w:unknown,args:unknown,env:unknown)=>['repo',args,env],(env:unknown)=>env,{definitions:{Policy:{const:{environmentChild:'CHILD'}}}},()=>({toString:()=> 'a'.repeat(32)}),compactResultCaptureV1,COMPACT_RESULT_ENV_V1,createInterface,()=>{});
  const result=await run({workspace:'/workspace',environment:{}},{scope:'compact',level:'hard',arguments:['cache','gc','--idle'],signal:new AbortController().signal,spawned:()=>{},progress:(line:string)=>progress.push(line)});
  expect(passed?.[COMPACT_RESULT_ENV_V1]).toBe('a'.repeat(32));expect(progress).toContain('progress');expect(result.exitCode).toBe(0);
  expect(compactResultOutcomeV1({transport:result.compaction,image:'rust',usefulBytes:100})).toBe(mode==='valid'?'futile':'failed');
 }
});

test('staged controller separates actual host delta from exact compact outcome',async()=>{
 const {resolve}=await import('node:path');
 const root='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/';
 const water=await import(resolve(root+'🟦️.ts'));
 const live=await import(resolve(root+'🎛️controller/🟦️.ts'));
 const {withDeadline}=await import(resolve('🧰️framework/🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts'));
 const {formatDiskBytesV1}=await import(resolve('🧰️framework/🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts'));
 const source=patched(root+'🎛️controller/🟦️.ts'),start=source.indexOf('export function createDiskWatermarkV1'),code=new Bun.Transpiler({loader:'ts'}).transformSync(source.slice(start)).replace('export function','function');
 const keys=['DISK_WATERMARK_POLICY_V1','decideDiskImagesV1','diskFloorLookaheadBytesV1','decideDiskWatermarkV1','diskImageReclaimV1','diskImageReclaimableBytesV1','diskFactsInodeMarksV1','diskWatermarkReclaimV1','diskWatermarkTextV1','resolveDiskImageMarksV1','resolveDiskWatermarksV1'];
 const extra=['formatDiskBytesV1','withDeadline','compactResultOutcomeV1','diskHostFutileUntilV1','diskCompactFutileUntilV1','inodesOf','requestedMarksV1'];
 const create=new Function(...keys,...extra,code+';return createDiskWatermarkV1')(...keys.map(k=>water[k]),formatDiskBytesV1,withDeadline,compactResultOutcomeV1,live.diskHostFutileUntilV1,live.diskCompactFutileUntilV1,(facts:any,marks:any)=>facts===undefined||marks===undefined?{}:{inodes:{freeFiles:facts.freeFiles,marks}},(marks:any,pending:number)=>pending>marks.softBytes?{...marks,softBytes:pending}:marks);
 for(const row of [{result:'busy',expected:'futile'},{result:'compacted',expected:'reclaimed'},{result:'missing',expected:'failed'}]){
  const G=1024**3,policy={...water.DISK_WATERMARK_POLICY_V1,reclaimMode:'enforce',floor:{...water.DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100}},nonce='a'.repeat(32);let free=20*G;
  const entry=row.result==='compacted'?{image:'fixture',scope:'image',result:'compacted',beforeBytes:2*G,afterBytes:0}:{image:'fixture',scope:'image',result:'busy'};
  const controller=create({policy,platform:'darwin',pid:1,facts:()=>({partition:'/',totalBytes:256*G,freeBytes:free}),images:()=>[{id:'fixture',capacityBytes:32*G,freeBytes:28*G,allocatedBytes:20*G}],now:()=>0,override:()=>({source:'default'}),lease:()=>()=>{},write:()=>{},publish:()=>{},run:async()=>{free+=G;return{exitCode:0,...row.result==='missing'?{}:{compaction:{nonce,receipt:{version:1,kind:'semio.cache.idle-compaction-result',nonce,entries:[entry]}}}};}});
  controller.tick('enforce');await new Promise<void>(done=>setImmediate(done));expect(controller.state().last?.outcome,row.result).toBe(row.expected);expect(controller.state().last?.freedBytes,row.result).toBe(G);await controller.stop();
 }
 {
  const G=1024**3,policy={...water.DISK_WATERMARK_POLICY_V1,reclaimMode:'enforce',floor:{...water.DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100}},nonce='a'.repeat(32);let free=20*G,at=0;const starts:string[]=[];
  const controller=create({policy,platform:'darwin',pid:1,facts:()=>({partition:'/',totalBytes:256*G,freeBytes:free}),images:()=>[{id:'fixture',capacityBytes:32*G,freeBytes:28*G,allocatedBytes:20*G}],now:()=>at,override:()=>({source:'default'}),lease:()=>()=>{},write:()=>{},publish:()=>{},run:async(request:any)=>{starts.push(request.scope);return{exitCode:0,compaction:{nonce,receipt:{version:1,kind:'semio.cache.idle-compaction-result',nonce,entries:[{image:'fixture',scope:'image',result:'busy'}]}}};}});
  const tick=async()=>{controller.tick('enforce');await new Promise<void>(done=>setImmediate(done));};
  await tick();at=15000;await tick();expect(starts).toEqual(['compact','compact']);at=30000;await tick();expect(starts).toEqual(['compact','compact','host']);free=10*G;at=31000;await tick();expect(starts.at(-1)).toBe('compact');await controller.stop();
 }
});

test('staged idle producer marks aggregated shards and preserves human-only calls',async()=>{
 const path='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts',source=patched(path),start=source.indexOf('   reclaimImages:async dryRun=>{'),end=source.indexOf('\n  });',start);
 expect(start).toBeGreaterThan(0);const code=new Bun.Transpiler({loader:'ts'}).transformSync('const value={'+source.slice(start,end)+'};return value.reclaimImages;');
 const lines:string[]=[],environment:Record<string,string>={},nonce='a'.repeat(32);
 const make=new Function('reclaimImages','process','COMPACT_RESULT_ENV_V1','repositoryCacheBudgetV1','root','writeResultLineV1','COMPACT_RESULT_PREFIX_V1',code);
 const action=make(async()=>[{partition:'rust',result:'compacted',beforeBytes:1000,afterBytes:100},{partition:'dependencies',result:'busy'}],{env:environment},COMPACT_RESULT_ENV_V1,()=>({partitions:{rust:{imageShards:{enabled:true}},dependencies:{}}}),'/workspace',(line:string)=>lines.push(line),COMPACT_RESULT_PREFIX_V1);
 await action(false);expect(lines).toEqual([]);environment[COMPACT_RESULT_ENV_V1]=nonce;await action(false);expect(lines).toHaveLength(1);
 const receipt=JSON.parse(lines[0]!.slice(COMPACT_RESULT_PREFIX_V1.length));expect(receipt.entries).toEqual([{image:'rust',scope:'partition',result:'compacted',beforeBytes:1000,afterBytes:100},{image:'dependencies',scope:'image',result:'busy'}]);await action(true);expect(lines).toHaveLength(1);
});

test('all staged TypeScript parses and Warden roster names its exact new dependency',async()=>{
 const paths=[real,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts','🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts'];
 for(const path of paths)expect(()=>new Bun.Transpiler({loader:'ts'}).transformSync(patched(path)),path).not.toThrow();
 const warden='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json',data=JSON.parse(patched(warden)),loop='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop',dependency='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧾️compact/🟦️.ts';
 const {resolve}=await import('node:path');expect(data.definitions.Sources.const.map((name:string)=>resolve(loop,name))).toContain(resolve(dependency));
});
