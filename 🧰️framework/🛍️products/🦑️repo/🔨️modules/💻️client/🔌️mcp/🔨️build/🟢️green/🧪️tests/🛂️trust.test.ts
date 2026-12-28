import {afterAll,expect,test} from "bun:test";
import {chmodSync,cpSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fleetFetchContextV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {syncFleetIdentityV1} from "../../../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {shareBuiltArtifactsV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1 as P,greenReceiptsV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {GREEN_CONTRACTS_V1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {adoptGreenRepoReleaseV1,publishGreenRepoReleaseV1,recordedGreenContractsV1,recordGreenContractsV1} from "../🟦️.ts";
import {verifyNativeReleaseReceiptV1} from "../../../📥️installation/✅️verification/🟨️.mjs";
import {greenAdoptionRefusalV1,type GreenAdoptionTrustV1,type NativeAdoptionSigningV1} from "../../../📥️installation/🛬️adoption/🟦️.ts";
import adoption from "../../../📥️installation/🛬️adoption/🧪️tests/🔣️.json" with {type:"json"};
import {nativeRepoLayoutV1} from "../../../📥️installation/✅️verification/🟨️.mjs";
import generationSchema from "../../../📥️installation/🧬️schema/🧬️generation.json" with {type:"json"};
import {writeReleasedHoldsV1} from "../../../../../📚️library/🏗️build/✋️holds/📤️publication/🧪️tests/🧫️released.ts";

/** 🛂️ Contract (blocker g1-server-1207): a fleet worker adopts the server-built payload of a green generation only under the native trust rule (published by its group server, the native record of the binary promoted and not withdrawn, the server's receipt verifies) and only after it re-signed the bytes itself, proved them with its own pin and wrote its own receipt; every other case compiles and says why.
 * @see ../../../../../🤝️shared-worktree/🔁️replica/🔄️native/README.md */
const scratch:string[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),`green-trust-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const template=directory("identity");mkdirSync(join(template,".cache","f"),{recursive:true});writeFileSync(join(template,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:template,key:"k"}));
await syncFleetIdentityV1({root:template});
const workspace=join(import.meta.dir,"..","..","..","..","..","..","..","..",".."),contractBytes=GREEN_CONTRACTS_V1.map(row=>readFileSync(join(workspace,...row.path.split("/"))));
const machine=(store:string)=>{
 const root=directory("machine");
 for(const row of GREEN_CONTRACTS_V1){const target=join(root,...row.path.split("/"));mkdirSync(dirname(target),{recursive:true});writeFileSync(target,readFileSync(join(workspace,...row.path.split("/"))));}
 mkdirSync(join(root,".cache","f"),{recursive:true});cpSync(join(template,".cache","f","identity"),join(root,".cache","f","identity"),{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-m01",groupId:"g1",storeRoot:store,key:"k"}));
 writeReleasedHoldsV1(root);
 mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});cpSync(join(template,".cache","f","identity","registration.json"),join(store,"v1","origins","g1-m01","fleet-auth.json"));
 const base=join(root,"out");mkdirSync(base,{recursive:true});
 return {root,base,binary:join(base,"repo"),home:directory("home"),publication:{owner:"green-trust-test",leaseDirectory:join(root,".cache","f","leases")},context:fleetFetchContextV1({},root,{storeRoot:store,remote:undefined})};
};
const mirror=(from:string)=>{const to=directory("store-mirror");cpSync(from,to,{recursive:true});return to;};
const host={platform:"darwin",arch:"arm64"},environment={SEMIO_LANGUAGE:"en"},closure="a".repeat(64),generation="d".repeat(64);
const sha=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");

/** 🏭️ The server's build: a frontend that embeds the contracts and the complete release receipt that binds its bytes. */
const serverBuild=(m:ReturnType<typeof machine>,body:string,receipt=true)=>async()=>{
 const bytes=Buffer.concat([Buffer.from(`#!/bin/sh\n# ${body}\nexit 0\n`),...contractBytes]);writeFileSync(m.binary,bytes);chmodSync(m.binary,0o755);
 const digest="5".repeat(64),facts={version:1,source:closure,lock:digest,configuration:digest,toolchain:digest,toolchainIdentity:"f".repeat(64),recipe:digest,plan:digest,observation:digest,binary:{name:"repo",sha256:receipt?sha(bytes):"0".repeat(64),bytes:bytes.length}};
 writeFileSync(join(m.base,"release-source.json"),JSON.stringify(facts)+"\n");
 await recordGreenContractsV1({root:m.root,binary:m.binary});
};
const publishServer=async(body:string,receipt=true)=>{
 const store=directory("store"),server=machine(store);
 await shareBuiltArtifactsV1({kind:"native-repo",name:P.name,sourceClosure:closure,identity:"toolchain-1",base:server.base,artifacts:["repo","release-source.json"],executables:["repo"],context:server.context,host,say:()=>{},environment},serverBuild(server,body,receipt));
 const result=await publishGreenRepoReleaseV1({binary:server.binary,context:server.context,generation,environment,host,say:()=>{}});
 expect(result.published,result.reason).toBe(true);
 return {store,server,receipt:greenReceiptsV1(store,"darwin-arm64")[0]!};
};

/** ✍️ TEST signer standing in for the worker's machine identity: appends the worker's mark to a copy with exactly the receipt's bytes; its pin proves only marked files. */
const mark="\n# signed by this worker\n";
const ownPin=(base:string,names:readonly string[])=>names.every(name=>readFileSync(join(base,name),"utf8").endsWith(mark));
let signatures=0;
const workerSigning=(prove=true):NativeAdoptionSigningV1=>({
 sign:async(source,facts,target)=>{signatures++;const bytes=readFileSync(source);if(sha(bytes)!==facts.binary.sha256)throw Error("bytes differ from verified compiler observation");const signed=Buffer.concat([bytes,Buffer.from(mark)]),file=join(target,"signed-"+facts.binary.name);writeFileSync(file,signed,{mode:0o755});return {source:file,facts:{...facts,binary:{...facts.binary,sha256:sha(signed),bytes:signed.length}}};},
 verify:()=>prove?ownPin:()=>false,
});
const trust=(binary:string,overrides:Partial<GreenAdoptionTrustV1>={},record:Partial<{publisher:string;promoted:boolean;withdrawn:string|null}>={}):GreenAdoptionTrustV1=>({server:"g1-m01",platform:"darwin",signing:workerSigning(),records:[{sha256:binary,publisher:"g1-m01",promoted:true,withdrawn:null,...record}],...overrides});
const adopt=async(store:string,options:Readonly<{trust?:GreenAdoptionTrustV1}>)=>{
 const worker=machine(mirror(store)),said:string[]=[];
 const result=await adoptGreenRepoReleaseV1({binary:worker.binary,publication:worker.publication,context:worker.context,home:worker.home,environment,host,say:line=>said.push(line),smoke:()=>true,verifyArtifact:ownPin,...options});
 return {worker,result,said};
};

test("the green trust rule gives the verdict of every shared row",()=>{
 for(const row of adoption.green)expect(greenAdoptionRefusalV1({...row,records:row.records}),row.name).toBe(row.expect as never);
});

test("blocker g1-server-1207: a server-published green generation is adopted on a worker after it re-signed the bytes, proved them with its own pin and wrote its own receipt",async()=>{
 const {store,server,receipt}=await publishServer("server build");
 const {worker,result,said}=await adopt(store,{trust:trust(receipt.binary.sha256)});
 expect(result.state,said.join("\n")).toBe("adopted");
 const installed=readFileSync(worker.binary);
 expect(installed.equals(Buffer.concat([readFileSync(server.binary),Buffer.from(mark)]))).toBe(true);
 expect(ownPin(worker.base,["repo"])).toBe(true);
 const own=verifyNativeReleaseReceiptV1(readFileSync(join(worker.base,"release-source.json"),"utf8"),"darwin",sha(installed),installed.length);
 expect([own.source,own.binary.sha256]).toEqual([closure,sha(installed)]);
 const manifest=JSON.parse(readFileSync(join(worker.base,"built-artifacts.json"),"utf8")) as {artifacts:{path:string;sha256:string}[]};
 expect(manifest.artifacts.find(row=>row.path==="repo")!.sha256).toBe(sha(installed));
 expect(recordedGreenContractsV1(worker.binary)).toEqual(receipt.contracts);
 const without=await adopt(store,{});
 expect(without.result.state,"without the trust of a worker a foreign signature is never accepted").toBe("build");
 expect(existsSync(without.worker.binary)).toBe(false);
},60_000);

test("a green generation of an untrusted publisher, of a withdrawn record, with a receipt that does not verify or a signature the worker's pin does not prove compiles and says why once",async()=>{
 const {store,receipt}=await publishServer("server build");
 const cases:[string,GreenAdoptionTrustV1,RegExp][]=[
  ["untrusted publisher",trust(receipt.binary.sha256,{server:"g1-server"}),/not published by the server of this group \/ der Eintrag wurde nicht vom Server dieser Gruppe/u],
  ["withdrawn",trust(receipt.binary.sha256,{},{withdrawn:"crashes"}),/native record of this binary is withdrawn \/ der native Eintrag dieser Binärdatei ist zurückgezogen/u],
  ["own pin refuses",trust(receipt.binary.sha256,{signing:workerSigning(false)}),/own signature could not be applied or proven/u],
 ];
 for(const [name,given,reason] of cases){
  const {worker,result,said}=await adopt(store,{trust:given});
  expect(result.state,name).toBe("build");
  expect(existsSync(worker.binary),name).toBe(false);
  expect(said.filter(line=>reason.test(line)),`${name}\n${said.join("\n")}`).toHaveLength(1);
 }
 const unbound=await publishServer("unbound receipt",false);
 const {result,said}=await adopt(unbound.store,{trust:trust(unbound.receipt.binary.sha256)});
 expect(result.state).toBe("build");
 expect(said.filter(line=>/receipt does not verify the binary \/ der Nachweis des Servers/u.test(line)),said.join("\n")).toHaveLength(1);
},120_000);

test("a server release is adopted without a daemon promotion: no native record, or one that was never promoted",async()=>{
 const {store,receipt}=await publishServer("server build");
 for(const [name,records] of [["no record",[]],["unpromoted",trust(receipt.binary.sha256,{},{promoted:false}).records]] as const){
  const {result,said}=await adopt(store,{trust:trust(receipt.binary.sha256,{records})});
  expect(result.state,name+"\n"+said.join("\n")).toBe("adopted");
 }
},120_000);

/** 🏠️ Activates the output of a worker as its installed generation, as the install does: the pointer, the pair receipt and the release receipt of the generation. */
const activate=(worker:ReturnType<typeof machine>)=>{
 const protocol=generationSchema.$defs.Protocol.const,root=nativeRepoLayoutV1(process.platform,worker.home,"").root,id="9".repeat(64),directory=join(root,protocol.directory,id);
 mkdirSync(directory,{recursive:true});
 const receipt=readFileSync(join(worker.base,"release-source.json"));writeFileSync(join(directory,"release-source.json"),receipt);
 writeFileSync(join(directory,protocol.receipt),JSON.stringify({frontend:sha(readFileSync(worker.binary)),platform:process.platform,release:sha(receipt),version:1}));
 writeFileSync(join(root,protocol.pointer),JSON.stringify({generation:id,mode:"release",source:"x",version:1}));
};

test("a re-signed adoption that is installed is current: a second install neither restores nor signs again, and its own receipt names what it re-signed",async()=>{
 const {store,receipt}=await publishServer("server build");
 const worker=machine(mirror(store)),checked:string[]=[],options={binary:worker.binary,publication:worker.publication,context:worker.context,home:worker.home,environment,host,say:()=>{},smoke:()=>true,trust:trust(receipt.binary.sha256),verifyArtifact:(base:string,names:readonly string[])=>{checked.push(base);return ownPin(base,names);}};
 signatures=0;
 expect((await adoptGreenRepoReleaseV1(options)).state).toBe("adopted");
 expect(signatures).toBe(1);
 const own=JSON.parse(readFileSync(join(worker.base,"release-source.json"),"utf8")) as {adopted?:unknown};
 expect(own.adopted).toEqual({generation:receipt.generation,binary:receipt.binary.sha256,release:receipt.release.sha256});
 activate(worker);
 const installed=readFileSync(worker.binary);signatures=0;checked.length=0;
 const said:string[]=[],second=await adoptGreenRepoReleaseV1({...options,say:line=>said.push(line),smoke:()=>{throw Error("an installed adoption is not smoked again");}});
 expect([second.state,second.receipt?.generation],said.join("\n")).toEqual(["current",receipt.generation]);
 expect(signatures,"no second signature").toBe(0);
 expect(checked.every(base=>base===worker.base),"no staged restore was proven").toBe(true);
 expect(readFileSync(worker.binary).equals(installed)).toBe(true);
 expect(recordedGreenContractsV1(worker.binary)).toEqual(receipt.contracts);
});
