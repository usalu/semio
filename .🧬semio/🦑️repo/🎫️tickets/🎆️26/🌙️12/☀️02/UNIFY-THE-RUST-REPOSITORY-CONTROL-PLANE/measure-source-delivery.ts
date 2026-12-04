import {createHash} from 'node:crypto';
import {readFile} from 'node:fs/promises';
import {pathToFileURL} from 'node:url';
import {join} from 'node:path';
const [root, executable, mode, stage] = process.argv.slice(2);
const library='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library';
const build=library+'/🏗️build';
const source=build+'/📥️source/🔏️closure';
const entry=build+'/⌨️command/⚙️runtime/🟦️.ts';
const load=(path:string)=>import(pathToFileURL(join(stage,path)).href);
const {privateRepositoryInvocationV1}=await load(library+'/🧪️testing/🧫️private-repository/📥️invocation/🟦️.ts');
const {createIssuedResourceControlV1}=await load('🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts');
const {captureCompilerBuildSourceInventoryV1,captureCompilerBuildSourceClosureV1}=await load(source+'/🏗️compiler/🟦️.ts');
const {buildSourceClosureTextV1}=await load(source+'/🟦️.ts');
const {withNativeSourceSnapshotV1}=await load(source+'/🧱️materialization/🟦️.ts');
const mark=()=>performance.now();
const result=await privateRepositoryInvocationV1(root)(async (original:any)=>{
 const control=createIssuedResourceControlV1(original,'test:source-delivery-comparison',120000), start=mark();
 if(mode==='inventory'||mode==='verified-inventory'){
  const inventory=await captureCompilerBuildSourceInventoryV1(root,entry,original,control,process.env);
  const {writeFile}=await import('node:fs/promises');
  await writeFile(process.argv[6]!,JSON.stringify(inventory));
  if(mode==='verified-inventory'){
   const {execFileSync}=await import('node:child_process');
   const served=await withNativeSourceSnapshotV1(executable,inventory,original,control,async (receipt:any)=>{
    execFileSync('/usr/bin/python3',[process.argv[7]!,executable,process.argv[6]!,receipt.file,JSON.stringify(receipt)],{stdio:'inherit',timeout:45000});
   });
   if(!served)throw Error('Materializer refused the active source inventory');
  }
  return {mode,files:inventory.files.length};
 }
 if(mode==='native'){
  const inventory=await captureCompilerBuildSourceInventoryV1(root,entry,original,control,process.env);const captured=mark();
  let output:any;
  const served=await withNativeSourceSnapshotV1(executable,inventory,original,control,async (receipt:any)=>{
   const bytes=await readFile(receipt.file);output={sha256:createHash('sha256').update(bytes).digest('hex'),bytes:bytes.length,receipt:receipt.sha256};
  });
  return {mode,files:inventory.files.length,captureMs:captured-start,deliveryAndReadMs:mark()-captured,served,...output};
 }
 const closure=await captureCompilerBuildSourceClosureV1(root,entry,original,control,process.env);const captured=mark();
 const result=buildSourceClosureTextV1(closure), bytes=Buffer.from(result.text);
 return {mode,files:closure.files.length,captureMs:captured-start,deliveryAndReadMs:mark()-captured,sha256:createHash('sha256').update(bytes).digest('hex'),bytes:bytes.length,receipt:result.sha256};
},{owner:'test:source-delivery-comparison',maximumElapsedMilliseconds:180000});
console.log(JSON.stringify(result));
