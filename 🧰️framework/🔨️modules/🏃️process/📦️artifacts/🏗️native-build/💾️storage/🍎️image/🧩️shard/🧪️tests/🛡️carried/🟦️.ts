import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{testScratchRootV1}from"../../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import{testPythonV1}from"../../../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{appendNativeImageShardEventV1,dismantleNativeImageShardsV1,type NativeImageShardLayoutV1,type NativeImageShardLifecycleV1}from"../../🟦️.ts";
import carried from"../🧫️carried.json"with{type:"json"};
import carriedSchema from"../🧫️carried.schema.json"with{type:"json"};
const GiB=1073741824;
test("carried paths prevent any shard dismantling under the ledger lock",async()=>{
 expect(validateJsonSchemaSubset(carriedSchema,carried)).toEqual([]);
 const python=testPythonV1();if(python===null)throw Error("Python required by the shard oracle");
 const model='import json,sys\nr=json.loads(sys.argv[1]); norm=lambda p:(p.replace("\\\\","/") if r["platform"]=="win32" else p).lower() if r["platform"] in ("win32","darwin") else p\na=norm(r["shard"]).split("/"); print(json.dumps(any(a[:len(b)]==b or b[:len(a)]==a for b in (norm(p).split("/") for p in r["carry"]))))';
 for(const row of carried){
  const directory=mkdtempSync(join(testScratchRootV1("shard"),"carry-")),calls:string[]=[],artifact=join(directory,"s","zzz","wasm-bindgen");let held=false;
  const lock=async<T>(body:()=>Promise<T>):Promise<T>=>{expect(held).toBe(false);held=true;try{return await body();}finally{held=false;}},lifecycle={retire:async(layout:NativeImageShardLayoutV1)=>{expect(held).toBe(true);calls.push(layout.id);rmSync(layout.directory,{recursive:true,force:true});}}as unknown as NativeImageShardLifecycleV1;
  try{
   mkdirSync(join(directory,"s","aaa"),{recursive:true});mkdirSync(join(directory,"s","zzz"),{recursive:true});writeFileSync(artifact,"locked wasm-bindgen");
   for(const [id,path]of [["aaa","unrelated"],["zzz",row.shard]])appendNativeImageShardEventV1(directory,{type:"born",id,key:id,root:0,path,capacityBytes:GiB,atMs:1});
   const witness=spawnSync(python,["-I","-c",model,JSON.stringify(row)],{encoding:"utf8"});expect(witness.status,witness.stderr).toBe(0);expect(JSON.parse(witness.stdout)).toBe(row.protected);
   const result=await dismantleNativeImageShardsV1({directory,now:()=>2,lifecycle,lock,protectedPaths:row.carry,platform:row.platform});
   expect(result.clean,row.id).toBe(!row.protected);expect(calls,row.id).toEqual(row.protected?[]:["aaa","zzz"]);expect(existsSync(artifact),row.id).toBe(row.protected);if(row.protected)expect(readFileSync(artifact,"utf8")).toBe("locked wasm-bindgen");
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});
