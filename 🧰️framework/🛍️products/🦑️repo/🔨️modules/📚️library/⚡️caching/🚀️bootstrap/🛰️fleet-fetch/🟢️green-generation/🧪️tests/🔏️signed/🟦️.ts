import{test,expect}from"bun:test";
import{generateKeyPairSync,sign,verify}from"node:crypto";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import schema from"../../🧬️schema/🔣️.json" with{type:"json"};
import cases from"./🔣️.json" with{type:"json"};
import{greenReceiptOfBuildV1,greenReceiptTextV1,greenReceiptVerifiedV1,greenVerifiedV1,greenSelectV1,greenPayloadIdentityV1}from"../../🟦️.ts";

test("signed green receipt binds the release and dispatcher",async()=>{
 const hex=(s:string)=>s.repeat(64),manifest={version:1 as const,kind:"native-repo" as const,name:"repo-release",sourceClosure:hex("a"),identity:"tool",artifacts:[{path:"repo",sha256:hex("b"),bytes:2},{path:"release.json",sha256:hex("c"),bytes:3},{path:"repo-dispatch",sha256:hex("d"),bytes:4}]},dispatcher={name:"repo-dispatch",sha256:hex("d"),bytes:4},body=greenReceiptOfBuildV1({manifest,releaseReceipt:{toolchainIdentity:"tool",dispatcher},generation:hex("e"),triple:"darwin-arm64",publisher:"test-origin",nowMs:1,smoke:{help:true,toolDispatch:true},contracts:{x:hex("f")}});
 expect(body).toBeDefined();if(!body)throw Error("Expected valid receipt body");const keys=generateKeyPairSync("ed25519"),signature={origin:"test-origin",value:sign(null,Buffer.from(greenReceiptTextV1(body)),keys.privateKey).toString("base64")},signed={...body,signature},validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Receipt"}),verifier=async(origin:string,text:string,value:string)=>origin===signature.origin&&verify(null,Buffer.from(text),keys.publicKey,Buffer.from(value,"base64")),db=new Database(":memory:");
 try{expect(validate(signed)).toBe(true);for(const row of cases){const changed=row.mutate==="release"?{...signed,release:{...signed.release,sha256:hex("1")}}:row.mutate==="dispatcher"?{...signed,dispatcher:{...dispatcher,sha256:hex("2")}}:row.mutate==="publisher"?{...signed,publisher:"other"}:signed,expected=db.query<{ok:number},[string]>("select json_extract(?1,'$.mutate')='none' ok").get(JSON.stringify(row))!,verified=await greenVerifiedV1(verifier,[changed]);expect(greenReceiptVerifiedV1(changed,verified),row.id).toBe(Boolean(expected.ok));expect(Boolean(expected.ok)).toBe(row.verified);}
 const verified=await greenVerifiedV1(verifier,[signed]);expect(greenReceiptVerifiedV1({...signed,release:{...signed.release,sha256:hex("1")}},verified)).toBe(false);expect(greenReceiptVerifiedV1(signed,new Set(verified))).toBe(false);const decision=greenSelectV1({receipts:[signed],verified,triple:body.triple,nowMs:2});expect(decision.order).toEqual([greenPayloadIdentityV1(signed)]);expect(greenSelectV1({receipts:[signed],verified:new Set(),triple:body.triple,nowMs:2}).action).toBe("build");
 expect(greenPayloadIdentityV1({...signed,release:{...signed.release,sha256:hex("1")}})).not.toBe(greenPayloadIdentityV1(signed));expect(greenPayloadIdentityV1({...signed,dispatcher:{...dispatcher,sha256:hex("2")}})).not.toBe(greenPayloadIdentityV1(signed));expect(greenSelectV1({receipts:[signed],verified,triple:body.triple,nowMs:2,installedBinary:signed.binary.sha256,installedRelease:hex("1")}).action).toBe("adopt");
 }finally{db.close();}
});

test("verification does not bless a receipt changed during the asynchronous verifier",async()=>{
 const row={version:1 as const,triple:"darwin-arm64",kind:"native-repo" as const,name:"repo-release",sourceClosure:"a".repeat(64),identity:"tool",toolchain:"tool",generation:"b".repeat(64),binary:{name:"repo",sha256:"c".repeat(64),bytes:1},release:{name:"release.json",sha256:"d".repeat(64),bytes:1},smoke:{help:true,toolDispatch:true},contracts:{x:"e".repeat(64)},publishedAtMs:1,publisher:"p",signature:{origin:"p",value:"s"}};
 const verified=await greenVerifiedV1(async()=>{row.release.sha256="f".repeat(64);return true;},[row]);expect(greenReceiptVerifiedV1(row,verified)).toBe(false);
});
