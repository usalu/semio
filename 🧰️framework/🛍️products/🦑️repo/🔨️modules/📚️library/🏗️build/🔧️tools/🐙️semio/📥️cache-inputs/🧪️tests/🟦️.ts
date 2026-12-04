import Ajv from "ajv";
import {expect,test} from "bun:test";
import {mkdir,mkdtemp,rm,symlink,truncate,writeFile} from "node:fs/promises";
import {closeSync,openSync,writeSync} from "node:fs";
import {dirname,join} from "node:path";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {createNativeSourceDigestReaderV1,SourceDigestChangedV1,SOURCE_DIGEST_WORKER_V1 as worker} from "../../../../📥️source/🔬️observation/🟦️.ts";
import schema from "../../../../📥️source/🔬️observation/🔣️.json" with {type:"json"};
import {semioFileDigestV1} from "../../🗄️store/🟦️.ts";
import {semioCacheInputDigestsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const executable=process.env.SEMIO_TEST_GRAPH_WORKER;
async function scratch(){
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!parent)throw Error("An explicit ticket artifact directory is required");
 await mkdir(parent,{recursive:true});
 return mkdtemp(join(parent,"digest-"));
}

test("cache input batches are serialized, deduplicated and bounded across tasks",async()=>{
 const paths=Array.from({length:worker.maximumFiles+3},(_,index)=>`source-${index}.txt`);
 const key=fixture.files[0]!.sha256,observed:string[][]=[];
 const stop=new AbortController();let active=0,peak=0;
 const collect=semioCacheInputDigestsV1(process.cwd(),stop.signal,async names=>{
  peak=Math.max(peak,++active);observed.push([...names]);
  await Bun.sleep(1);
  active--;
  return names.map(()=>key);
 });
 const [first,second]=await Promise.all([collect(paths),collect(paths.toReversed())]);
 expect(peak).toBe(1);
 expect(observed.map(batch=>batch.length)).toEqual([worker.maximumFiles,3]);
 expect(observed.flat()).toEqual(paths);
 expect(first).toEqual(paths.map(()=>key));
 expect(second).toEqual(first);
 stop.abort();
 await expect(collect(["different.txt"])).rejects.toThrow();
 expect(observed).toHaveLength(2);
});

test("a refused observation retains the local file behavior without failing an unrelated digest",async()=>{
 const root=await scratch();
 try{
  await writeFile(join(root,"one.txt"),fixture.files[0]!.body);
  const collect=semioCacheInputDigestsV1(root,new AbortController().signal,async names=>names.map(()=>null));
  const [missing,found]=await Promise.allSettled([collect(["missing.txt","one.txt"]),collect(["one.txt"])]);
  expect(missing.status).toBe("rejected");
  expect(found).toEqual({status:"fulfilled",value:[fixture.files[0]!.sha256]});
 }finally{await rm(root,{recursive:true,force:true});}
});

test.skipIf(!executable)("an issued physical reader matches portable digests and refuses out-of-root paths",async()=>{
 const root=await scratch();
 try{
  for(const row of fixture.files){const path=join(root,row.path);await mkdir(dirname(path),{recursive:true});await writeFile(path,row.body);}
  if(process.platform!=="win32"){
   await symlink(join(root,"source.txt"),join(root,"sources/symlink.txt"));
   await symlink(join(root,"sources"),join(root,"alias"));
  }
  const ajv=new Ajv({strict:false});
  const valid=ajv.compile(schema),reply=ajv.compile({$ref:"#/definitions/Result",definitions:schema.definitions});
  const selected=[...fixture.files.map(row=>row.path),...fixture.refused,"unpaired-\ud800.txt","x".repeat(500)];
  expect(valid({version:1,paths:selected})).toBe(true);
  expect(valid({version:1,paths:selected,root})).toBe(false);
  const expected=fixture.files.map(row=>new Bun.CryptoHasher("sha256").update(row.body).digest("hex"));
  expect(expected).toEqual(fixture.files.map(row=>row.sha256));
  const envelope=createScriptProcessEnvelope({version:1,owner:"test:source-digests",maximumElapsedMilliseconds:15000},{},Date.now());
  await withScriptProcessEnvelope(envelope,async original=>{
   const controller=new AbortController();
   const control=createIssuedResourceControlV1(original,"test:source-digests",13000);
   const read=createNativeSourceDigestReaderV1(executable!,original,control);
   const digests=await read(root,selected,controller.signal);
   expect(reply({version:1,digests})).toBe(true);
   expect(digests).toEqual([...expected,...Array.from({length:fixture.refused.length+2},()=>null)]);
   expect(await read(root,Array.from({length:worker.maximumFiles+1},()=>"source.txt"),controller.signal)).toBeUndefined();
   const {files,bytesPerFile}=fixture.scale,text="a".repeat(bytesPerFile);
   const large=Array.from({length:files},(_,index)=>`sources/input-${index}.txt`);
   for(const name of large)await writeFile(join(root,name),text);
   const start=performance.now(),native=await read(root,large,controller.signal),nativeMs=performance.now()-start;
   const retainedStart=performance.now(),retained=await Promise.all(large.map(path=>semioFileDigestV1(join(root,path),controller.signal))),retainedMs=performance.now()-retainedStart;
   expect(native).toEqual(retained);
   console.error("Source digest comparison",JSON.stringify({files,bytes:files*bytesPerFile,nativeMs,retainedMs}));
   const unstable=join(root,"sources/unstable.txt");
   await writeFile(unstable,"fixture");
   await truncate(unstable,worker.maximumFileBytes);
   const handle=openSync(unstable,"r+"),byte=Buffer.from([0]);
   const change=setInterval(()=>{byte[0]=1-byte[0]!;writeSync(handle,byte,0,1,0);},1);
   try{await expect(read(root,["sources/unstable.txt"],controller.signal)).rejects.toBeInstanceOf(SourceDigestChangedV1);}
   finally{clearInterval(change);closeSync(handle);}
   const pending=read(root,["sources/unstable.txt"],controller.signal);
   const stop=setTimeout(()=>controller.abort(),10);
   try{await expect(pending).rejects.toThrow();}finally{clearTimeout(stop);}
   controller.abort();
   await expect(read(root,selected,controller.signal)).rejects.toThrow();
  });
 }finally{await rm(root,{recursive:true,force:true});}
},20000);
