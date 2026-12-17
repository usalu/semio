import {expect,test} from "bun:test";
import {createHash,createPublicKey,verify} from "node:crypto";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {ensureFleetIdentityV1,signFleetDocumentV1,verifyFleetDocumentV1} from "../../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {createRemoteOperationsV1} from "../../👷️worker/🟦️.ts";
import {nativeSourceSignatureTextV1,NATIVE_SOURCE_SIGNATURE_LABEL_V1} from "../🔏️signature/🟦️.ts";

test("worker document signature binds its origin, operation, token and held evidence",async()=>{
 const root=mkdtempSync(join(tmpdir(),"native-source-sign-"));
 try{
  const {registration}=await ensureFleetIdentityV1({root,originId:"g1-m04",group:"g1"}),source={version:1,algorithm:"sha256-path-content-v1",digest:"a".repeat(64),files:1},evidence={version:1,source,platform:"linux",arch:"x64",terminal:{version:1,token:"b".repeat(32),snapshotDigest:"sha256:"+"c".repeat(64),resultSha256:"d".repeat(64)}},text=nativeSourceSignatureTextV1("g1-m04","test-file",evidence as never),signed=signFleetDocumentV1(root,"worker",NATIVE_SOURCE_SIGNATURE_LABEL_V1,text)!;
  expect(signed.origin).toBe("g1-m04");const key=createPublicKey({key:Buffer.from(registration.keys.worker!,"base64url"),format:"der",type:"spki"}),message=Buffer.from(`semio-fleet-v1-document\n${NATIVE_SOURCE_SIGNATURE_LABEL_V1}\n${text}`);expect(verify(null,message,key,Buffer.from(signed.signature,"base64url"))).toBe(true);
  const registry={refresh:async()=>{},learn:async()=>{},key:(origin:string,role:string)=>origin==="g1-m04"&&role==="worker"?key:undefined,status:()=>({status:"ok"}),groupOf:()=>"g1",origins:()=>({})} as never;
  expect(await verifyFleetDocumentV1(registry,signed.origin,"worker",NATIVE_SOURCE_SIGNATURE_LABEL_V1,text,signed.signature)).toBe(true);expect(await verifyFleetDocumentV1(registry,signed.origin,"worker",NATIVE_SOURCE_SIGNATURE_LABEL_V1,text+"x",signed.signature)).toBe(false);expect(nativeSourceSignatureTextV1("g1-m05","test-file",evidence as never)).not.toBe(text);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("worker signs only its accepted held native receipt using its worker key",async()=>{
 const root=mkdtempSync(join(tmpdir(),"native-worker-sign-"));
 try{
  const {registration}=await ensureFleetIdentityV1({root,originId:"g1-m04",group:"g1"}),cut={"g1-m01":{segment:2,bytes:50}},replica={origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"d"},source={version:1,algorithm:"sha256-path-content-v1",digest:"a".repeat(64),files:1},nativeSource={version:1,source,platform:process.platform,arch:process.arch},token="1".repeat(32),request={version:1,kind:"operation",nonce:token,operation:{id:"test-file",arguments:{json:true,paths:["a.rs"]}},target:{kind:"worker",name:"g1-m04"},cut,language:"en",budget:{seconds:60,memoryMegabytes:64},nativeSource};
  const worker=createRemoteOperationsV1({root,replica:replica as never,repo:"/bin/repo",environment:{},capabilities:["test"],available:async()=>20000,waitMilliseconds:0,pollMilliseconds:1,sleep:async()=>{}}),begun=await worker.begin(request as never,new AbortController().signal);expect(begun.kind).toBe("run");if(begun.kind!=="run")return;
  const directory=begun.env.SEMIO_TEST_ARTIFACT_DIR!,result=JSON.stringify({status:"passed",files:[{file:"a.rs",mode:"cargo",status:"passed",pass:1,fail:0}]},null,2),terminal={version:1,token,snapshotDigest:"sha256:"+"b".repeat(64),resultSha256:createHash("sha256").update(result).digest("hex")},evidence={version:1,source,platform:process.platform,arch:process.arch,terminal};writeFileSync(begun.env.SEMIO_TEST_FILE_RESULT!,result);writeFileSync(join(directory,"snapshot-terminal-"+token+".json"),JSON.stringify(terminal));writeFileSync(join(directory,"snapshot-native-"+token+".json"),JSON.stringify(evidence));
  const streams=await begun.finish!({exitCode:0,stdout:new Uint8Array(),stderr:new Uint8Array()} as never),answer=JSON.parse(new TextDecoder().decode(streams.stdout)),key=createPublicKey({key:Buffer.from(registration.keys.worker!,"base64url"),format:"der",type:"spki"}),text=nativeSourceSignatureTextV1("g1-m04","test-file",answer.nativeSource),signed=Buffer.from(`semio-fleet-v1-document\n${NATIVE_SOURCE_SIGNATURE_LABEL_V1}\n${text}`);expect(answer.status).toBe("done");expect(typeof answer.nativeSignature).toBe("string");expect(verify(null,signed,key,Buffer.from(answer.nativeSignature,"base64url"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("worker refuses native execution before spawning if its signing identity is absent",async()=>{
 const root=mkdtempSync(join(tmpdir(),"native-worker-no-key-"));
 try{const cut={"g1-m01":{segment:2,bytes:50}},replica={origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"d"},source={version:1,algorithm:"sha256-path-content-v1",digest:"a".repeat(64),files:1},request={version:1,kind:"operation",nonce:"1".repeat(32),operation:{id:"test-file",arguments:{json:true,paths:["a.rs"]}},target:{kind:"worker",name:"g1-m04"},cut,language:"en",budget:{seconds:60,memoryMegabytes:64},nativeSource:{version:1,source,platform:process.platform,arch:process.arch}},worker=createRemoteOperationsV1({root,replica:replica as never,repo:"/bin/repo",environment:{},capabilities:["test"],available:async()=>20000,waitMilliseconds:0});expect((await worker.begin(request as never,new AbortController().signal)).kind).toBe("refuse");}finally{rmSync(root,{recursive:true,force:true});}
});
