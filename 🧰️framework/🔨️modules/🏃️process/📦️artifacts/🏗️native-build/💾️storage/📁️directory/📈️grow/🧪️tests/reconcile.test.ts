/** 🧾️ Contract: a growth reconciles every disagreement between receipt and anchor that provably describes the same live partition (the anchor stands, the receipt is rewritten from it, an audit row names the fields) and refuses, naming both values in English and German, when the two describe different partitions: the outcome equals an independent Python model on every case. */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import fixture from"./reconcile.json"with{type:"json"};
import{nativeDirectoryAnchorBytesV1}from"../../🟦️.ts";
import{growNativeDirectoryV1,type NativeDirectoryReconciliationV1}from"../🟦️.ts";

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const MiB=1048576,OLD=64*MiB,NEW=96*MiB;
type Case=(typeof fixture.cases)[number]&Record<string,unknown>;



const build=(row:Case)=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"reconcile-")));roots.push(root);
 const directory=join(root,"d");mkdirSync(join(directory,"v"),{recursive:true});mkdirSync(join(directory,"m"),{recursive:true});
 const live=statSync(join(directory,"v"),{bigint:true}),underlying={dev:String(live.dev),ino:String(live.ino),mode:Number(live.mode)};
 writeFileSync(join(directory,"fixed.dir"),nativeDirectoryAnchorBytesV1({filesystemBytes:OLD-MiB,maximumPhysicalBytes:OLD,underlying}));
 const anchor=statSync(join(directory,"fixed.dir")),delta=(text:unknown,base:number)=>typeof text!=="string"?base:base+Number(eval(text.replace("MiB",String(MiB))));
 const patch=(row.receipt??{}) as Record<string,string>;
 const mount=row.mountAsNumbers===true?{dev:Number(underlying.dev),ino:Number(underlying.ino),mode:underlying.mode}:{...underlying,...typeof row.mountIno==="string"?{ino:String(BigInt(underlying.ino)+1n)}:{}};
 if(typeof row.liveIno==="string")writeFileSync(join(directory,"fixed.dir"),nativeDirectoryAnchorBytesV1({filesystemBytes:OLD-MiB,maximumPhysicalBytes:OLD,underlying:{...underlying,ino:String(BigInt(underlying.ino)+1n)}}));
 const file=statSync(join(directory,"fixed.dir"));
 writeFileSync(join(directory,"image.json"),JSON.stringify({version:1,mountDirectory:mount,platform:"linux",dev:delta(patch.dev,anchor.dev),ino:delta(patch.ino,anchor.ino),size:delta(patch.size,typeof row.liveIno==="string"?file.size:anchor.size),filesystemBytes:delta(patch.filesystemBytes,OLD-MiB),maximumPhysicalBytes:delta(patch.maximumPhysicalBytes,OLD)})+"\n");
 return directory;
};

test("reconciliation outcomes equal the independent Python model on every case",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dirname,"reconcile.py")],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const independent=JSON.parse(run.stdout) as Record<string,{outcome:string;fields?:string[]}>;
 for(const row of fixture.cases as Case[]){
  expect(independent[row.id as string],row.id as string).toEqual(row.expected as never);
  const directory=build(row),audits:NativeDirectoryReconciliationV1[]=[];
  if(row.expected.outcome==="foreign"){
   let message="";try{growNativeDirectoryV1(directory,NEW,{audit:value=>audits.push(value)});}catch(error){message=(error as Error).message;}
   expect(message,row.id as string).toContain("describe different partitions");expect(message).toContain("beschreiben verschiedene Partitionen");expect(message).toContain("\"ino\"");expect(audits).toEqual([]);
   continue;
  }
  const grown=growNativeDirectoryV1(directory,NEW,{audit:value=>audits.push(value)});
  expect(grown,row.id as string).toEqual({fromBytes:OLD,toBytes:NEW});
  const anchor=JSON.parse(readFileSync(join(directory,"fixed.dir"),"utf8")) as {maximumPhysicalBytes:number;filesystemBytes:number},receipt=JSON.parse(readFileSync(join(directory,"image.json"),"utf8")) as {maximumPhysicalBytes:number;filesystemBytes:number;size:number;ino:number};
  const file=statSync(join(directory,"fixed.dir"));
  expect(anchor.maximumPhysicalBytes).toBe(NEW);expect(receipt.maximumPhysicalBytes).toBe(NEW);expect(receipt.filesystemBytes).toBe(NEW-MiB);expect(receipt.size).toBe(file.size);expect(receipt.ino).toBe(file.ino);
  if(row.expected.outcome==="reconciled"){expect(audits.length,row.id as string).toBe(1);expect(audits[0]!.fields).toEqual(row.expected.fields);expect(audits[0]!.anchorMaximumBytes).toBe(OLD);}
  else expect(audits).toEqual([]);
 }
});
