from pathlib import Path
import difflib,os,re
root=Path.cwd();ticket=Path(__file__).parent
base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build')
producer=base/'🧹️cache-gc/⌨️command/🟦️.ts';real=base/'🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts';controller=base/'🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts';module=base/'🌡️host-capacity/🧹️disk-watermark/🧾️compact/🟦️.ts';schema=base/'🌡️host-capacity/🧹️disk-watermark/🧾️compact/🔣️.json';warden=Path('🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json');loop=Path('🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts')
changes=[]
def edit(path,replacements):
 before=(root/path).read_text();after=before
 for old,new in replacements:
  if after.count(old)!=1: raise ValueError(f'preimage mismatch {path} {old[:90]} count={after.count(old)}')
  after=after.replace(old,new,1)
 changes.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile='a/'+str(path),tofile='b/'+str(path)))
def relative(source,target):
 value=os.path.relpath(target,source.parent);return value if value.startswith('.') else './'+value
for path,src in [(module,'compact-result-contract.ts'),(schema,'compact-attribution.schema.json')]:
 if (root/path).exists():raise ValueError(f'new path already exists {path}')
 changes.extend(difflib.unified_diff([], (ticket/src).read_text().splitlines(keepends=True),fromfile='/dev/null',tofile='b/'+str(path)))
testfile=module.parent/'🧪️tests/🟦️.test.ts';vectors=module.parent/'🧪️tests/🔣️.json'
for path in (testfile,vectors):
 if (root/path).exists():raise ValueError(f'new test path already exists {path}')
test=(ticket/'compact-result-contract.test.ts').read_text().replace("'./compact-result-contract.ts'","'../🟦️.ts'").replace("'./compact-attribution-vectors.json'","'./🔣️.json'").replace("'./compact-attribution.schema.json'","'../🔣️.json'")
for path,text in [(testfile,test),(vectors,(ticket/'compact-attribution-vectors.json').read_text())]:
 changes.extend(difflib.unified_diff([],text.splitlines(keepends=True),fromfile='/dev/null',tofile='b/'+str(path)))
producertext=(root/producer).read_text()
dry=re.search(r'  if\(dryRun\)\{for\(const partition of order\).*?return;\}',producertext)
if dry is None:raise ValueError('dry-run branch mismatch')
edit(producer,[
 ('import {existsSync,lstatSync} from "node:fs";',f'import {{COMPACT_RESULT_ENV_V1,COMPACT_RESULT_PREFIX_V1}} from "{relative(producer,module)}";\nimport {{existsSync,lstatSync}} from "node:fs";'),
 (dry.group(),dry.group().replace('return;}','return [];}')),
 ('   else if(row.result==="busy"||row.result==="failed")writeResultLineV1("Image "+row.partition+" not compacted: "+(row.message??row.result)+" / Image "+row.partition+" nicht verdichtet: "+(row.message??row.result));\n  }\n };','   else if(row.result==="busy"||row.result==="failed")writeResultLineV1("Image "+row.partition+" not compacted: "+(row.message??row.result)+" / Image "+row.partition+" nicht verdichtet: "+(row.message??row.result));\n  }\n  return results;\n };'),
 ('   reclaimImages:dryRun=>reclaimImages(["rust","dependencies","graph","products","tools","diagnostics","nx"],dryRun),','''   reclaimImages:async dryRun=>{
    const results=await reclaimImages(["rust","dependencies","graph","products","tools","diagnostics","nx"],dryRun),nonce=process.env[COMPACT_RESULT_ENV_V1];
    if(!dryRun&&nonce!==undefined&&/^[a-f0-9]{32}$/u.test(nonce)){
     const budget=repositoryCacheBudgetV1(root),entries=results.map(row=>{const declared=budget.partitions[row.partition as RepositoryCachePartitionIdV1];return {image:row.partition,scope:declared!==undefined&&declared.imageShards?.enabled!==true?"image":"partition",result:row.result,...row.result==="compacted"?{beforeBytes:row.beforeBytes,afterBytes:row.afterBytes}:{}};});
     writeResultLineV1(COMPACT_RESULT_PREFIX_V1+JSON.stringify({version:1,kind:"semio.cache.idle-compaction-result",nonce,entries}));
    }
   },''')])
edit(real,[
 ('import {spawn} from "node:child_process";',f'import {{COMPACT_RESULT_ENV_V1,compactResultCaptureV1,type CompactTransportV1}} from "{relative(real,module)}";\nimport {{randomBytes}} from "node:crypto";\nimport {{spawn}} from "node:child_process";'),
 ('request:DiskWatermarkRunRequestV1):Promise<Readonly<{exitCode:number|null}>>{','request:DiskWatermarkRunRequestV1):Promise<Readonly<{exitCode:number|null;compaction?:CompactTransportV1}>>{'),
 ('  const ledger=request.arguments[0]==="cache"&&request.arguments[1]==="gc";','  const ledger=request.arguments[0]==="cache"&&request.arguments[1]==="gc",nonce=request.scope==="compact"?randomBytes(16).toString("hex"):undefined,capture=nonce===undefined?undefined:compactResultCaptureV1(nonce);'),
 ('...request.environment,...ledger?{[recoverySchema.definitions.Policy.const.environmentChild]:"1"}:{}','...request.environment,...ledger?{[recoverySchema.definitions.Policy.const.environmentChild]:"1"}:{},...nonce===undefined?{}:{[COMPACT_RESULT_ENV_V1]:nonce}'),
 ('  for(const stream of[child.stdout,child.stderr])if(stream!==null)createInterface({input:stream}).on("line",line=>{note(line);request.progress(line);});','  if(child.stdout!==null)createInterface({input:child.stdout}).on("line",line=>{if(capture?.line(line))return;note(line);request.progress(line);});\n  if(child.stderr!==null)createInterface({input:child.stderr}).on("line",line=>{note(line);request.progress(line);});'),
 ('accept({exitCode:code});','const compaction=capture?.finish();accept({exitCode:code,...compaction===undefined?{}:{compaction}});')])
edit(controller,[
 ('import {formatDiskBytesV1}',f'import {{compactResultOutcomeV1,type CompactTransportV1}} from "{relative(controller,module)}";\nimport {{formatDiskBytesV1}}'),
 ('run(request:DiskWatermarkRunRequestV1):Promise<Readonly<{exitCode:number|null}>>','run(request:DiskWatermarkRunRequestV1):Promise<Readonly<{exitCode:number|null;compaction?:CompactTransportV1}>>'),
 ('   let exitCode:number|null=null,failed=false;','   let exitCode:number|null=null,failed=false,compaction:CompactTransportV1|undefined;'),
 ('   try{exitCode=(await withDeadline(','   try{const runResult=await withDeadline('),
 ('publish();}}))).exitCode;}','publish();}}));exitCode=runResult.exitCode;compaction=runResult.compaction;}'),
 ('failed||exitCode!==0?"failed":freedFiles!==undefined?','failed||exitCode!==0?"failed":job.scope==="compact"?compactResultOutcomeV1({transport:compaction,image:job.image,usefulBytes:policy.usefulBytes}):freedFiles!==undefined?')])
warden_rel=relative(loop,module)
warden_text=(root/warden).read_text();line=next(line for line in warden_text.splitlines() if 'disk-watermark/🎛️controller/🟦️.ts' in line)
edit(warden,[(line,line+'\n        "'+warden_rel+'",')])
tests=base/'🌡️host-capacity/🧹️disk-watermark/🧪️tests/🟦️.ts'
backoff=base/'🌡️host-capacity/🧹️disk-watermark/🧪️tests/💽️compact-backoff.test.ts'
fixture='const compactReceipt=(image:string,bytes:number)=>({nonce:"a".repeat(32),receipt:{version:1,kind:"semio.cache.idle-compaction-result",nonce:"a".repeat(32),entries:[{image,scope:image.includes("/")?"partition":"image",result:"compacted",beforeBytes:bytes,afterBytes:0}]}});\n'
regression='''test("unrelated free space never credits a busy image",async()=>{
 const G=1024**3,policy={...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce" as const,floor:{...DISK_WATERMARK_POLICY_V1.floor,lookaheadSharePercent:100}},nonce="a".repeat(32);let free=20*G;
 const controller=createDiskWatermarkV1({policy,platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:256*G,freeBytes:free}),images:()=>[{id:"fixture",capacityBytes:32*G,freeBytes:28*G,allocatedBytes:20*G}],now:()=>0,override:()=>({source:"default"}),lease:()=>()=>undefined,write:()=>{},publish:()=>{},run:async()=>{free+=G;return{exitCode:0,compaction:{nonce,receipt:{version:1,kind:"semio.cache.idle-compaction-result",nonce,entries:[{image:"fixture",scope:"image",result:"busy"}]}}};}});
 controller.tick("enforce");await new Promise<void>(done=>setImmediate(done));expect(controller.state().last?.outcome).toBe("futile");expect(controller.state().last?.freedBytes).toBe(G);await controller.stop();
});

'''
edit(tests,[
 ('const GIB=1024**3,python=',fixture+'const GIB=1024**3,python='),
 ('    running=undefined;accept({exitCode:code});}};','    running=undefined;accept({exitCode:code,...request.scope==="compact"?{compaction:compactReceipt(request.image!,spec.hostFreesBytes!)}:{}});}};')])
edit(backoff,[
 ('test("compaction cooldown matches independent arithmetic",()=>{',fixture+'\n'+regression+'test("compaction cooldown matches independent arithmetic",()=>{'),
 ('if(scenario==="useful"&&starts.length===2)free+=policy.usefulBytes;return{exitCode:0};','if(scenario==="useful"&&starts.length===2)free+=policy.usefulBytes;return{exitCode:0,...request.scope==="compact"?{compaction:compactReceipt(request.image!,scenario==="useful"&&starts.length===2?policy.usefulBytes:0)}:{}};'),
 ('starts.push(request.scope);return{exitCode:0};','starts.push(request.scope);return{exitCode:0,...request.scope==="compact"?{compaction:compactReceipt(request.image!,0)}:{}};')])
(ticket/'compact-integration.patch').write_text(''.join(changes))
print('Staged integrated patch. Verify Warden roster and sealed-child promotion separately.')
