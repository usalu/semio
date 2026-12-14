import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile,stat} from "node:fs/promises";
import {tmpdir} from "node:os";
import {chmodSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotProtocolV1,verifyCheckoutSnapshotV1,type CheckoutSnapshotFileObserverV1} from "../🟦️.ts";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {makeTestTreeWritableV1} from "../../../🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./verify-cancel.json" with {type:"json"};

function fixtureTree(){
 const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"vs-")),root=join(scratch,"w"),state=join(scratch,"m");
 mkdirSync(root);
 for(const file of fixture.files)writeFileSync(join(root,file.name),file.text);
 return {scratch,root,state};
}

test("verification reports progress and refuses a cancelled copy observation",async()=>{
 const {scratch,root,state}=fixtureTree(),stop=new AbortController(),reason=Error("verification cancelled");
 const db=new Database(":memory:");try{expect(new Ajv().validate({type:"object",required:["version","files","cancelAfter"],properties:{version:{const:1},files:{type:"array",items:{type:"object",required:["name","text"],properties:{name:{type:"string"},text:{type:"string"}},additionalProperties:false}},cancelAfter:{type:"integer",minimum:1}},additionalProperties:false},fixture)).toBe(true);const snapshot=await captureCheckoutSnapshotV1({workspace:root,state,environment:{SEMIO_LAND_CACHE:join(scratch,"base")},entries:fixture.files.map(file=>file.name)});let progress=0;await expect(verifyCheckoutSnapshotV1(snapshot.root,{signal:stop.signal,onProgress:()=>{if(++progress===fixture.cancelAfter)stop.abort(reason);}})).rejects.toBe(reason);expect(progress).toBe((db.query("select ? as count").get(fixture.cancelAfter)as{count:number}).count);expect((await verifyCheckoutSnapshotV1(snapshot.root)).ok).toBe(true);}finally{db.close();makeTestTreeWritableV1(scratch);rmSync(scratch,{recursive:true,force:true});}
});

test("strict copied-source verification refuses a changed symbolic link",async()=>{
 if(process.platform==="win32")return;
 const {scratch,root,state}=fixtureTree();
 try{symlinkSync("package.json",join(root,"alias"));const snapshot=await captureCheckoutSnapshotV1({workspace:root,state,environment:{SEMIO_LAND_CACHE:join(scratch,"base")},entries:[...fixture.files.map(file=>file.name),"alias"]});expect((await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true})).ok).toBe(true);unlinkSync(join(snapshot.root,"alias"));symlinkSync("Cargo.toml",join(snapshot.root,"alias"));const changed=await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true});expect(changed.ok).toBe(false);expect(changed.changed).toContain("alias");}finally{makeTestTreeWritableV1(scratch);rmSync(scratch,{recursive:true,force:true});}
});

test("bounded byte observers keep strict traversal, missing files and cancellation verdicts",async()=>{
 const {scratch,root,state}=fixtureTree();
 const extra="extra.txt",stop=new AbortController(),reason=Error("verification cancelled in the byte observer"),fileNames=fixture.files.map(file=>file.name);
 try{
  const snapshot=await captureCheckoutSnapshotV1({workspace:root,state,environment:{SEMIO_LAND_CACHE:join(scratch,"base")},entries:fileNames,readOnly:false});
  const check=async(batch:CheckoutSnapshotFileObserverV1["read"])=>{
   const calls:string[][]=[];
   const result=await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true,fileObserver:{maximumFiles:1,read:async(files,signal)=>{calls.push([...files]);return batch(files,signal);}}});
   expect(calls.flat().sort()).toEqual(fileNames.filter(file=>!result.changed.includes(file)).sort());
   expect(calls.every(call=>call.length===1)).toBe(true);
   expect(result).toEqual(await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true}));
   return result;
  };
  const hashes=async(files:readonly string[])=>Promise.all(files.map(async file=>{
   const path=join(snapshot.root,file),info=await stat(path);
   return {sha256:createHash("sha256").update(await readFile(path)).digest("hex"),executable:(info.mode&0o111)!==0};
  }));
  expect((await check(hashes)).ok).toBe(true);
  expect((await check(async()=>undefined)).ok).toBe(true);
  expect((await check(async()=>[null])).ok).toBe(true);
  await expect(verifyCheckoutSnapshotV1(snapshot.root,{fileObserver:{maximumFiles:1,read:async()=>[]}})).rejects.toThrow("build.invalid-checkout-byte-observation");
  if(process.platform!=="win32")chmodSync(snapshot.root,0o700);
  const rowsPath=join(snapshot.root,checkoutSnapshotProtocolV1().rowsName),recorded=await readFile(rowsPath);
  chmodSync(rowsPath,0o644);
  const swapped=await verifyCheckoutSnapshotV1(snapshot.root,{fileObserver:{maximumFiles:1,read:async files=>{
   writeFileSync(rowsPath,Buffer.concat([recorded,Buffer.from("\n")]));
   return hashes(files);
  }}});
  expect(swapped.ok).toBe(false);
  expect(swapped.digest).not.toBe(snapshot.digest);
  writeFileSync(rowsPath,recorded);
  writeFileSync(join(snapshot.root,extra),"extra bytes");
  unlinkSync(join(snapshot.root,fileNames[0]!));
  if(process.platform!=="win32")symlinkSync(extra,join(snapshot.root,"another-link"));
  expect(await check(hashes)).toMatchObject({ok:false,changed:[fileNames[0]],extra:process.platform==="win32"?[extra]:["another-link",extra]});
  await expect(verifyCheckoutSnapshotV1(snapshot.root,{signal:stop.signal,fileObserver:{maximumFiles:1,read:async()=>{stop.abort(reason);return undefined;}}})).rejects.toBe(reason);
 }finally{makeTestTreeWritableV1(scratch);rmSync(scratch,{recursive:true,force:true});}
});
