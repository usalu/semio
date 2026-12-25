import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {generateKeyPairSync,sign} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {captureCheckoutSnapshotV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {makeTestTreeWritableV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {readIssuedScriptProcessEnvelopeV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {ensureFleetIdentityV1,fleetRegistrationPathV1,signFleetDocumentV1,type FleetRegistryV1} from "../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {readSignedRetainedRustWorkerRequestV1,retainedRustWorkerRequestTextV1,RETAINED_RUST_WORKER_REQUEST_LABEL_V1,type RetainedRustWorkerRequestV1} from "../📸️retained/👷️worker/📥️request.ts";
import {withRetainedRustWorkerOriginalV1,requireRetainedRustWorkerOriginalV1} from "../📸️retained/👷️worker/🪪️original.ts";
import {withRetainedRustWorkerSourceV1} from "../📸️retained/👷️worker/🟦️.ts";
import {verifyRetainedRustWorkerCompletionV1} from "../📸️retained/👷️worker/📤️complete.ts";
import {consumeRetainedRustWorkerNonceV1,RETAINED_RUST_NONCE_POLICY_V1} from "../📸️retained/👷️worker/🎟️nonce.ts";
import {retainedRustReceiptTextV1,RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,type RetainedRustExecutionInvocationV1,type RetainedRustHarnessOutcomeV1} from "../📸️retained/🧾️receipt/🟦️.ts";
import fixture from "./retained-original.json" with {type:"json"};

const fixed={version:1,kind:"retained-rust-worker",submitter:"g1-submit",worker:"g1-worker",nonce:"e".repeat(32),language:"en",budgetSeconds:5,compilerGeneration:"b".repeat(64),implementationDigest:"9".repeat(64),cut:{"g1-b":{segment:2,bytes:5},"g1-a":{segment:1,bytes:8}},selector:{version:1,digest:"a".repeat(64),manifest:"Cargo.toml",package:"sample",target:{kind:"lib"},filter:"case"}} as const;
const document=(label:string,text:string)=>Buffer.from(["semio-fleet-v1-document",label,text].join("\n"));

test("retained Rust submit authentication binds the named worker and exact request",async()=>{
 const sql=new Database(":memory:"),submit=generateKeyPairSync("ed25519"),worker=generateKeyPairSync("ed25519"),now=1_000_000;
 const registry:FleetRegistryV1={refresh:async()=>{},learn:async()=>{},groupOf:()=>"g1",status:()=>({status:"ok"}),origins:()=>({}),keys:()=>({status:"ok"}),key:(origin,role)=>origin===fixed.submitter&&role==="submit"?submit.publicKey:undefined};
 try{
  for(const row of fixture.cases){
   const request={...fixed,worker:row.worker,platform:row.platform,issuedAtMs:now-row.age,expiresAtMs:now+row.ends} as RetainedRustWorkerRequestV1;
   const signature=sign(null,document(RETAINED_RUST_WORKER_REQUEST_LABEL_V1,retainedRustWorkerRequestTextV1(request)),(row.signer==="submit"?submit:worker).privateKey).toString("base64url");
   const changed=row.change==="cut"?{...request,cut:{"g1-c":{segment:1,bytes:1}}}:row.change==="selector"?{...request,selector:{...request.selector,filter:"changed"}}:request;
   const oracle=sql.query("select (?1='g1-worker' and ?2='darwin-arm64' and ?3>=0 and ?4>0 and ?5='submit' and ?6='none') as accepted").get(row.worker,row.platform,row.age,row.ends,row.signer,row.change);
   expect(oracle,row.id).toEqual({accepted:Number(row.accepted)});
   const outcome=readSignedRetainedRustWorkerRequestV1({request:changed,signature},{worker:fixed.worker,platform:"darwin-arm64",now,maximumMilliseconds:100_000},registry);
   if(row.accepted)expect(await outcome,row.id).toEqual(request);else await expect(outcome,row.id).rejects.toThrow();
  }
 }finally{sql.close();}
});

test("authenticated retained work opens one exact Worker Original and completes a fixture receipt",async()=>{
 const base=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"rust-original-"))),workspace=join(base,"worker"),submitRoot=join(base,"submit"),store=join(base,"fleet");
 const put=(path:string,data:unknown)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,typeof data==="string"?data:JSON.stringify(data));};
 try{
  const {platform,arch}=process;
  if((platform!=="darwin"&&platform!=="linux"&&platform!=="win32")||(arch!=="arm64"&&arch!=="x64"))throw Error("Fixture requires a native worker platform");
  put(join(workspace,"Cargo.toml"),"[workspace]");
  put(join(workspace,".cache","f","machine.json"),{originId:fixed.worker,groupId:"g1",storeRoot:store});
  for(const [root,origin] of [[workspace,fixed.worker],[submitRoot,fixed.submitter]] as const){
   const {registration}=await ensureFleetIdentityV1({root,originId:origin,group:"g1"});
   put(fleetRegistrationPathV1(store,origin),registration);
  }
  const now=Date.now(),origin=join(store,"v1","origins",fixed.worker);
  put(join(origin,"ready.json"),{version:1,origin:fixed.worker,platform,state:"ready",ready:true,stage:"tools",stageIndex:4,stageCount:5,attempts:1,refusal:null,updatedMs:now});
  put(join(origin,"head.json"),{});
  put(join(workspace,".cache","f","replica-cut.json"),{version:1,origin:fixed.worker,wallMs:now,cursors:fixed.cut});
  const retained=await captureCheckoutSnapshotV1({workspace,entries:["Cargo.toml"],settle:false,retention:{minimumFreeBytes:0}});
  const request:RetainedRustWorkerRequestV1={...fixed,issuedAtMs:now,expiresAtMs:now+15000,platform:platform+"-"+arch as RetainedRustWorkerRequestV1["platform"],selector:{...fixed.selector,digest:retained.digest}};
  const signed=signFleetDocumentV1(submitRoot,"submit",RETAINED_RUST_WORKER_REQUEST_LABEL_V1,retainedRustWorkerRequestTextV1(request))!;
  const bytes=new TextEncoder().encode(JSON.stringify({request,signature:signed.signature}));
  const signal=new AbortController().signal;
  let stale:(()=>unknown)|undefined;
  const receipt=await withRetainedRustWorkerOriginalV1(workspace,bytes,request.implementationDigest,signal,async(binding,original,control,registry)=>{
   expect(requireRetainedRustWorkerOriginalV1(workspace,original,control)).toBe(binding);
   stale=()=>requireRetainedRustWorkerOriginalV1(workspace,original,control);
   expect(()=>requireRetainedRustWorkerOriginalV1(workspace,{...original},control)).toThrow();
   expect(()=>requireRetainedRustWorkerOriginalV1(workspace,original,{...control})).toThrow();
   expect(()=>requireRetainedRustWorkerOriginalV1(submitRoot,original,control)).toThrow();
   const capabilities=readIssuedScriptProcessEnvelopeV1(original).capabilities;
   expect(capabilities).toMatchObject({sourceRoot:binding.sourceRoot,repositoryRoot:workspace,command:{program:"repo:retained-rust-worker",manifest:join(binding.sourceRoot,"Cargo.toml")},network:{offline:true}});
   await withRetainedRustWorkerSourceV1(workspace,binding.request.selector,control.signal,async source=>{
    expect(realpathSync(source.root)).toBe(binding.sourceRoot);
    expect(source.digest).toBe(binding.request.selector.digest);
   });
   const digest=(letter:string)=>letter.repeat(64);
   const invocation:RetainedRustExecutionInvocationV1={version:1,worker:request.worker,nonce:request.nonce,selector:request.selector,binary:"sample",implementationDigest:request.implementationDigest,
    authority:{platform,arch,triple:"fixture-host",compiler:{generation:request.compilerGeneration,program:digest("c"),sysroot:digest("d"),linker:digest("e")},store:{allocation:"fixture",backing:digest("f")},capacity:{id:"a".repeat(32),parallelism:1}}};
   const harness:RetainedRustHarnessOutcomeV1={verdict:"passed",exitCode:0,executed:1,ignored:0,executableDigest:digest("1"),terminalDigest:digest("2")};
   const workerSigned=signFleetDocumentV1(workspace,"worker",RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,retainedRustReceiptTextV1(invocation,harness))!;
   const fixture={version:1 as const,invocation,harness,signature:workerSigned.signature};
   await verifyRetainedRustWorkerCompletionV1(request,fixture,registry);
   await expect(verifyRetainedRustWorkerCompletionV1({...request,compilerGeneration:digest("9")},fixture,registry)).rejects.toThrow();
   return fixture;
  });
  expect(receipt.harness.verdict).toBe("passed");
  expect(stale).toBeDefined();
  expect(stale).toThrow();
  await expect(withRetainedRustWorkerOriginalV1(workspace,bytes,request.implementationDigest,signal,async()=>{throw Error("Replay callback should not enter");})).rejects.toThrow("Fresh retained Rust worker nonce required");
  const nonceWorker=new URL("../📸️retained/👷️worker/🎟️nonce.ts",import.meta.url).href;
  const replay=Bun.spawnSync([process.execPath,"-e","import {consumeRetainedRustWorkerNonceV1 as check} from "+JSON.stringify(nonceWorker)+"; try{await check("+JSON.stringify(workspace)+","+JSON.stringify(request.nonce)+","+String(request.expiresAtMs)+",new AbortController().signal); process.exitCode=2;}catch(error){console.log(error.message);}"]);
  expect(replay.exitCode,replay.stderr.toString()).toBe(0);
  expect(replay.stdout.toString().trim()).toBe("Fresh retained Rust worker nonce required");
 }finally{makeTestTreeWritableV1(base);rmSync(base,{recursive:true,force:true});}
});

test("a saturated retained Rust nonce roster expires markers around its control directory",async()=>{
 const workspace=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"rust-nonce-full-"))),signal=new AbortController().signal;
 const root=join(workspace,".cache","f","retained-rust-nonces"),control=join(root,"leases"),now=Date.now(),expires=now+30000;
 const expired=join(root,"0".repeat(32)+".json"),staged=join(root,".claim-"+"b".repeat(16)),next="f".repeat(32);
 try{
  mkdirSync(root,{recursive:true,mode:0o700});mkdirSync(control,{mode:0o700});
  for(let index=0;index<RETAINED_RUST_NONCE_POLICY_V1.maximumNonces;index++){
   writeFileSync(join(root,index.toString(16).padStart(32,"0")+".json"),String(expires),{mode:0o600});
  }
  writeFileSync(staged,String(expires),{mode:0o600});
  await expect(consumeRetainedRustWorkerNonceV1(workspace,next,expires,signal)).rejects.toThrow("Fresh retained Rust worker nonce required");
  expect(existsSync(staged)).toBe(false);
  expect(existsSync(join(root,next+".json"))).toBe(false);
  writeFileSync(expired,String(now-1));
  await consumeRetainedRustWorkerNonceV1(workspace,next,expires,signal);
  expect(existsSync(expired)).toBe(false);
  expect(existsSync(control)).toBe(true);
  expect(readdirSync(root).length).toBe(RETAINED_RUST_NONCE_POLICY_V1.maximumNonces+1);
  await expect(consumeRetainedRustWorkerNonceV1(workspace,next,expires,signal)).rejects.toThrow("Fresh retained Rust worker nonce required");
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
