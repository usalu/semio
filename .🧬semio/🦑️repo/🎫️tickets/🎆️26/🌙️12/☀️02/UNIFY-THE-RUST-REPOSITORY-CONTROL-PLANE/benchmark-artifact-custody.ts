import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,rmSync,statfsSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
const repository=process.cwd(),root=resolve(process.argv[2]!),data=join(root,"payload"),receipt=join(root,"image.json"),count=Number(process.argv[3]??3000),scope=join(repository,"🧰️framework/🔨️modules");
const {withArtifactRelativeDirectoryV1,takeArtifactRelativeNativeProfileV1}=await import(join(scope,"📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts"));
const {readNativeImageRetirementFileV1}=await import(join(scope,"🏃️process/📦️artifacts/🏗️native-build/💾️storage/📄️retirement-file/🟦️.ts"));
const {readProtectedArtifactInputV1,protectedArtifactPhysicalReadCheckpointV1}=await import(join(scope,"🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/🌐️platform/🧮️read-plan/🟦️.ts"));
const hashes=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex"),names=Array.from({length:count},(_,index)=>"item-"+index);
mkdirSync(data,{recursive:true});
const input=Buffer.from("admitted artifact bytes\n".repeat(128));
const expected=hashes(input),metadata=Buffer.from(JSON.stringify({version:1,fixture:"bounded artifact receipt"})),receiptDigest=hashes(metadata);
writeFileSync(receipt,metadata);
for(const name of names)writeFileSync(join(data,name),input);
const ancestors=[];
for(let directory=data;;directory=dirname(directory)){
 const row=lstatSync(directory,{bigint:true});ancestors.push({directory,dev:row.dev,ino:row.ino,mode:row.mode});
 if(dirname(directory)===directory)break;
}
const sample=async(mode:string)=>{
 let checks=0,receiptReads=0,published=0;
 const started=performance.now(),readDeadline=started+90000;
 const abort=new AbortController();
 const full=()=>{
  receiptReads++;
  for(const a of ancestors){const row=lstatSync(a.directory,{bigint:true});assert.ok(row.isDirectory()&&!row.isSymbolicLink()&&row.dev===a.dev&&row.ino===a.ino&&row.mode===a.mode);}
  assert.ok(statfsSync(data).blocks>0);
  assert.equal(hashes(readNativeImageRetirementFileV1(receipt,4096).bytes),receiptDigest);
 };
 const authority=()=>{if(abort.signal.aborted||performance.now()>=readDeadline)throw Error("benchmark cancelled");if(++checks>count*128)throw Error("benchmark work exceeded");};
 const checkpoint=mode==="repeated"?{check(){authority();full();},settle(){authority();full();}}:protectedArtifactPhysicalReadCheckpointV1(authority,full);
 const {check}=checkpoint;
 await withArtifactRelativeDirectoryV1(data,check,async directory=>{
  for(const name of names){const named=await directory.entry(name);assert.equal(named.size,BigInt(input.length));
   await directory.withFile(name,async file=>{
    const before=file.stat();assert.equal(before.ino,named.ino);
    const hash=createHash("sha256");
    await readProtectedArtifactInputV1(file,input.length,{decoded:196608},piece=>hash.update(piece),{check,step:async()=>{published++;await new Promise<void>(done=>setImmediate(done));check();}});
    assert.equal(hash.digest("hex"),expected);assert.deepEqual(file.stat(),before);
   },{maximumReadBytes:196608});
   assert.deepEqual(await directory.entry(name),named);
  }
 });
 checkpoint.settle();
 return{mode,files:count,bytes:count*input.length,elapsedMilliseconds:Math.round(performance.now()-started),checks,receiptReads,published,descriptorProfile:takeArtifactRelativeNativeProfileV1()};
};
try{
 for(const mode of ["repeated","scoped","scoped","repeated"])console.log(JSON.stringify(await sample(mode)));
 const checkpoint=protectedArtifactPhysicalReadCheckpointV1(()=>{},()=>{
  if(hashes(readNativeImageRetirementFileV1(receipt,4096).bytes)!==receiptDigest)throw Error("receipt changed before settlement");
 },()=>0);
 await withArtifactRelativeDirectoryV1(data,checkpoint.check,async directory=>{
  await directory.withFile(names[0]!,async file=>assert.equal(file.stat().size,BigInt(input.length)));
  writeFileSync(receipt,Buffer.from(metadata).fill(0));
 });
 assert.throws(checkpoint.settle,/receipt changed before settlement/);
 console.log(JSON.stringify({sameLengthReceiptMutation:"refused at settlement"}));
}finally{rmSync(root,{recursive:true,force:true});}
