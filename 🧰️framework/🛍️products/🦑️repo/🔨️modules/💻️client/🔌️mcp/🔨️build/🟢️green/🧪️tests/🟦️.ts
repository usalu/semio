import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {chmodSync,cpSync,existsSync,linkSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {fleetFetchContextV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {syncFleetIdentityV1} from "../../../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {shareBuiltArtifactsV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1 as P,greenReceiptsV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {GREEN_CONTRACTS_V1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {dirname} from "node:path";
import {adoptGreenRepoReleaseV1,greenInstalledV1,publishGreenRepoReleaseV1,recordedGreenContractsV1,recordGreenContractsV1,recordRetainedGreenContractsV1,requireGreenAdoptionV1,requireGreenPublicationV1} from "../🟦️.ts";
import {selectNativeGreenContractReaderV1} from "../🔬️observation/🟦️.ts";
import observationFixtures from "./🔣️.json" with {type:"json"};
import stagedRestore from "./staged-restore.json" with {type:"json"};
import observationSchema from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🔬️observation/🔣️.json" with {type:"json"};
import {writeReleasedHoldsV1} from "../../../../../📚️library/🏗️build/✋️holds/📤️publication/🧪️tests/🧫️released.ts";

/** 🟢️ Contract: an install publishes its generation; another machine installs it instead of compiling; a payload that fails its digest or smoke leaves the build output untouched and falls back to the local compile; the installed newest green generation is `current`.
 * @see ../🟦️.ts */
const scratch:string[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),`green-adopt-${label}-`));scratch.push(path);return path;};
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
 return {root,base,binary:join(base,"repo"),home:directory("home"),publication:{owner:"green-adoption-test",leaseDirectory:join(root,".cache","f","leases")},context:fleetFetchContextV1({},root,{storeRoot:store,remote:undefined})};
};
const mirror=(from:string)=>{const to=directory("store-mirror");cpSync(from,to,{recursive:true});return to;};
const host={platform:"darwin",arch:"arm64"},environment={SEMIO_LANGUAGE:"en"},closure="a".repeat(64),generation="d".repeat(64);
const sha=(text:string|Buffer)=>createHash("sha256").update(text).digest("hex");
const build=(m:ReturnType<typeof machine>,body:string,source=closure)=>async()=>{writeFileSync(m.binary,Buffer.concat([Buffer.from(`#!/bin/sh\n# ${body}\nexit 0\n`),...contractBytes]));chmodSync(m.binary,0o755);writeFileSync(join(m.base,"release-source.json"),JSON.stringify({version:1,source,toolchainIdentity:"f".repeat(64),binary:{name:"repo"}})+"\n");await recordGreenContractsV1({root:m.root,binary:m.binary});};
const publish=async(m:ReturnType<typeof machine>,body:string,source=closure,nowMs=Date.now(),make?:()=>Promise<void>)=>{
 await shareBuiltArtifactsV1({kind:"native-repo",name:P.name,sourceClosure:source,identity:"toolchain-1",base:m.base,artifacts:["repo","release-source.json"],executables:["repo"],context:m.context,host,say:()=>{},environment},make??build(m,body,source));
 const lines:string[]=[],result=await publishGreenRepoReleaseV1({binary:m.binary,context:m.context,generation,environment,host,say:line=>lines.push(line),nowMs});
 return {result,lines};
};

test("an install publishes its generation, a second machine installs it instead of compiling, and the output is placed whole",async()=>{
 const storeOne=directory("store-one"),one=machine(storeOne),{result,lines}=await publish(one,"first");
 expect(result.published,lines.join("\n")).toBe(true);
 expect(lines[0]).toContain("published");
 const receipt=greenReceiptsV1(storeOne,"darwin-arm64")[0]!;
 expect([receipt.sourceClosure,receipt.binary.sha256,receipt.smoke,receipt.publisher,receipt.toolchain]).toEqual([closure,sha(readFileSync(one.binary)),{help:true,toolDispatch:true},"g1-m01","f".repeat(64)]);
 const two=machine(mirror(storeOne)),said:string[]=[];
 const adopted=await adoptGreenRepoReleaseV1({binary:two.binary,publication:two.publication,context:two.context,home:two.home,environment,host,say:line=>said.push(line),smoke:()=>true});
 expect(adopted.state,said.join("\n")).toBe("adopted");
 expect(readFileSync(two.binary).equals(readFileSync(one.binary))).toBe(true);
 expect(readFileSync(join(two.base,"release-source.json"),"utf8")).toBe(readFileSync(join(one.base,"release-source.json"),"utf8"));
 expect(existsSync(join(two.base,"built-artifacts.json"))).toBe(true);
 expect(recordedGreenContractsV1(two.binary)).toEqual(receipt.contracts);
  const strict=machine(mirror(storeOne));
  const strictResult=await adoptGreenRepoReleaseV1({binary:strict.binary,publication:strict.publication,context:strict.context,home:strict.home,environment,host,say:()=>{},smoke:()=>true,source:P.sourceGreenOnly});
  expect(strictResult.state).toBe("adopted");
  expect(requireGreenAdoptionV1(P.sourceGreenOnly,strictResult)).toBe(true);
  expect(readFileSync(strict.binary).equals(readFileSync(one.binary))).toBe(true);
 await requireGreenPublicationV1({binary:two.binary,context:two.context,generation,environment,host,say:()=>{}});
 rmSync(join(two.root,P.contractsDirectory),{recursive:true,force:true});
 expect(said.some(line=>line.includes("installing the green generation"))).toBe(true);
 const again=await adoptGreenRepoReleaseV1({binary:two.binary,publication:two.publication,context:two.context,home:two.home,environment,host,say:()=>{},smoke:()=>{throw Error("a payload that is already here is not smoked again");}});
 expect(again.state).toBe("adopted");
 expect(recordedGreenContractsV1(two.binary)).toEqual(receipt.contracts);
 await requireGreenPublicationV1({binary:two.binary,context:two.context,generation,environment,host,say:()=>{}});
});

test("Green signing proof gates both a staged restore and the matching local payload before smoke",async()=>{
 const store=directory("signing"),publisher=machine(store);
 expect((await publish(publisher,"fixture")).result.published).toBe(true);
 const receiver=machine(mirror(store)),checked:string[]=[];
 let approved=false,smokes=0;
 const options={binary:receiver.binary,publication:receiver.publication,context:receiver.context,home:receiver.home,environment,host,say:()=>{},
  verifyArtifact:(base:string,executables:readonly string[])=>{expect(executables).toEqual(["repo"]);checked.push(base);return approved;},
  smoke:()=>{smokes++;return true;}};
 expect((await adoptGreenRepoReleaseV1(options)).state).toBe("build");
 expect(smokes).toBe(0);
 expect(existsSync(receiver.binary)).toBe(false);
 expect(checked).toHaveLength(1);
 expect(checked[0]).not.toBe(receiver.base);
 approved=true;
 expect((await adoptGreenRepoReleaseV1(options)).state).toBe("adopted");
 approved=false;
 checked.length=0;
 expect((await adoptGreenRepoReleaseV1(options)).state).toBe("build");
 expect(checked[0]).toBe(receiver.base);
 expect(checked).toHaveLength(1);
 expect(smokes).toBe(1);
 expect(readFileSync(receiver.binary)).toEqual(readFileSync(publisher.binary));
});

test("bundle verification refuses a staged restore before replacing the current output",async()=>{
 const store=directory("release-proof"),publisher=machine(store);
 expect((await publish(publisher,"fixture")).result.published).toBe(true);
 const receiver=machine(mirror(store)),prior=stagedRestore.prior,db=new Database(":memory:");
 writeFileSync(receiver.binary,prior);
 const paths:string[]=[];
 const outcome=await shareBuiltArtifactsV1({
  kind:"native-repo",name:P.name,sourceClosure:closure,identity:"toolchain-1",base:receiver.base,
  artifacts:["repo","release-source.json"],executables:["repo"],context:receiver.context,host,say:()=>{},environment,
  verifyArtifact:base=>{
   paths.push(base);
    const output=base===receiver.base,oracle=db.query("select case when ?1 then ?2 else ?3 end as accepted").get(output,stagedRestore.outputApproved,stagedRestore.candidateApproved) as {accepted:number};
    return !!oracle.accepted;
  },
 },async()=>{
  expect(readFileSync(receiver.binary,"utf8")).toBe(prior);
   await build(receiver,stagedRestore.replacement)();
 });
 expect(outcome.source).not.toBe("restored");
 expect(paths).toHaveLength(2);
 expect(paths[0]).not.toBe(receiver.base);
 expect(paths[1]).toBe(receiver.base);
 expect(readFileSync(receiver.binary,"utf8")).toContain("replacement");
  expect(paths.map(path=>path===receiver.base?"output":"candidate")).toEqual(stagedRestore.expectedCalls);
  db.close();
});

test("publish-only bundle offers the existing approved bytes without restore or more production",async()=>{
 const store=directory("signer-bootstrap"),publisher=machine(store);
 const artifacts=["repo","release-source.json"],request={kind:"native-repo",name:P.name,sourceClosure:closure,identity:"approved-signer",base:publisher.base,artifacts,
  executables:["repo"],context:publisher.context,environment,host,say:()=>{}} as const;
 await build(publisher,"already signed")();
 const expected=readFileSync(publisher.binary);
 const offered=await shareBuiltArtifactsV1({...request,publishOnly:true,verifyArtifact:base=>readFileSync(join(base,"repo")).equals(expected)},async()=>{});
 expect(offered.published).toBe(true);
 expect((await publishGreenRepoReleaseV1({binary:publisher.binary,context:publisher.context,generation,environment,host,say:()=>{},recoverMissingContracts:async()=>{throw Error("unexpected recovery");}})).outcome).toBe("published");
 const receiver=machine(mirror(store));
 expect((await adoptGreenRepoReleaseV1({binary:receiver.binary,publication:receiver.publication,context:receiver.context,home:receiver.home,environment,host,smoke:()=>true,say:()=>{}})).state).toBe("adopted");
 expect(readFileSync(receiver.binary)).toEqual(expected);
});

test("publishing the same binary again, as an install of an adopted generation does, never refreshes its age",async()=>{
 const store=directory("store"),one=machine(store);
 expect((await publish(one,"first",closure,1000)).result.published).toBe(true);
 const twice=await publishGreenRepoReleaseV1({binary:one.binary,context:one.context,generation,environment,host,say:()=>{},nowMs:9_999_999});
 expect(twice.published).toBe(false);
 expect(greenReceiptsV1(store,"darwin-arm64").map(row=>row.publishedAtMs)).toEqual([1000]);
});

test("the installed newest green generation is current; an older installed one is replaced by the newest",async()=>{
 const store=directory("store"),one=machine(store);
 await publish(one,"first",closure,Date.now()-5000);
 const next=machine(store);await publish(next,"second","b".repeat(64),Date.now());
 const receipts=greenReceiptsV1(store,"darwin-arm64");expect(receipts.length).toBe(2);
 const install=(home:string,binary:string,release:string)=>{const root=join(home,".local","share","semio","repo");mkdirSync(join(root,"g",generation),{recursive:true});writeFileSync(join(root,"current.json"),JSON.stringify({generation,mode:"release",source:"x",version:1}));writeFileSync(join(root,"g",generation,"pair.json"),JSON.stringify({frontend:binary,platform:"darwin",release,version:1}));};
 const worker=machine(store);
 install(worker.home,receipts[0]!.binary.sha256,receipts[0]!.release.sha256);
 expect(greenInstalledV1(worker.home,{},"darwin")).toEqual({generation,binary:receipts[0]!.binary.sha256,release:receipts[0]!.release.sha256});
 const current=await adoptGreenRepoReleaseV1({binary:worker.binary,publication:worker.publication,context:worker.context,home:worker.home,environment,host,say:()=>{},smoke:()=>true});
 expect([current.state,current.receipt?.binary.sha256]).toEqual(["current",receipts[0]!.binary.sha256]);
 const old=machine(store);install(old.home,receipts[1]!.binary.sha256,receipts[1]!.release.sha256);
 const replaced=await adoptGreenRepoReleaseV1({binary:old.binary,publication:old.publication,context:old.context,home:old.home,environment,host,say:()=>{},smoke:()=>true});
 expect([replaced.state,replaced.receipt?.binary.sha256]).toEqual(["adopted",receipts[0]!.binary.sha256]);
 expect(greenInstalledV1(directory("none"),{},"darwin")).toBeUndefined();
});

test("a payload that fails its smoke, and a store without any receipt, leave the build output untouched and send the caller to compile",async()=>{
 const store=directory("store"),one=machine(store);await publish(one,"first");
 const two=machine(mirror(store));writeFileSync(two.binary,"previous local build");
 const said:string[]=[],smoked=await adoptGreenRepoReleaseV1({binary:two.binary,publication:two.publication,context:two.context,home:two.home,environment,host,say:line=>said.push(line),smoke:()=>false});
 expect([smoked.state,smoked.reason]).toEqual(["build","unrestorable"]);
 expect(readFileSync(two.binary,"utf8")).toBe("previous local build");
 expect(said.some(line=>line.includes("rejected")&&line.includes("smoke failed"))).toBe(true);
  const strict=machine(mirror(store));writeFileSync(strict.binary,"previous local build");
  const strictFailure=await adoptGreenRepoReleaseV1({binary:strict.binary,publication:strict.publication,context:strict.context,home:strict.home,environment,host,say:()=>{},smoke:()=>false,source:P.sourceGreenOnly});
  expect([strictFailure.state,strictFailure.reason]).toEqual(["build","unrestorable"]);
  expect(()=>requireGreenAdoptionV1(P.sourceGreenOnly,strictFailure,{environment,host})).toThrow(/unrestorable/u);
  expect(readFileSync(strict.binary,"utf8")).toBe("previous local build");
 const empty=machine(directory("empty-store")),none=await adoptGreenRepoReleaseV1({binary:empty.binary,publication:empty.publication,context:empty.context,home:empty.home,environment,host,say:()=>{}});
 expect([none.state,none.reason]).toEqual(["build","none"]);
 const noStore=await adoptGreenRepoReleaseV1({binary:empty.binary,publication:empty.publication,context:fleetFetchContextV1({},empty.root,{storeRoot:undefined,remote:undefined}),home:empty.home,environment,host,say:()=>{}});
 expect([noStore.state,noStore.reason]).toEqual(["build","no fleet store"]);
});

test("a contract record write failure leaves the existing payload untouched",async()=>{
 const store=directory("store"),one=machine(store);await publish(one,"first");
 const two=machine(mirror(store));writeFileSync(two.binary,"previous local build");
 writeFileSync(join(two.root,P.contractsDirectory),"block directory");
 const result=await adoptGreenRepoReleaseV1({binary:two.binary,publication:two.publication,context:two.context,home:two.home,environment,host,say:()=>{},smoke:()=>true});
 expect([result.state,result.reason]).toEqual(["build","unrestorable"]);
 expect(readFileSync(two.binary,"utf8")).toBe("previous local build");
});

test("a receipt whose payload record is gone is skipped for an older one that still restores",async()=>{
 const store=directory("store"),one=machine(store);await publish(one,"older","c".repeat(64),Date.now()-9000);
 const second=machine(store);await publish(second,"newer","b".repeat(64),Date.now()-1000);
 const two=machine(mirror(store)),setup=join(two.context.storeRoot!,"v1","fleet","setup");
 const [newest]=greenReceiptsV1(two.context.storeRoot,"darwin-arm64");
 const {setupKeyPartsV1,setupClassV1}=await import("../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🟦️.ts");
 const {builtArtifactsInputsV1}=await import("../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts");
 const key=setupKeyPartsV1(`built:native-repo:${P.name}`,builtArtifactsInputsV1(newest!),"host",["repo","release-source.json","built-artifacts.json"],setupClassV1("host",host)!).key;
 rmSync(join(setup,key+".json"));
 const said:string[]=[],result=await adoptGreenRepoReleaseV1({binary:two.binary,publication:two.publication,context:two.context,home:two.home,environment,host,say:line=>said.push(line),smoke:()=>true});
 expect(result.state,said.join("\n")).toBe("adopted");
 expect(readFileSync(two.binary,"latin1")).toContain("older");
});

test("the policy names the switch the readiness stage sets",()=>{
 expect([P.sourceEnvironment,P.sourceGreen,P.sourceLive]).toEqual(["SEMIO_REPO_INSTALL_SOURCE","green","live"]);
});

test("the Green publisher requires contracts bound to the exact retained source and artifact",async()=>{
 const store=directory("store"),release=machine(store);
 await shareBuiltArtifactsV1({kind:"native-repo",name:P.name,sourceClosure:closure,identity:"toolchain-1",base:release.base,
  artifacts:["repo","release-source.json"],executables:["repo"],context:release.context,host,say:()=>{},environment},async()=>{
   writeFileSync(release.binary,Buffer.concat([Buffer.from("#!/bin/sh\nexit 0\n"),...contractBytes]));
   chmodSync(release.binary,0o755);
   writeFileSync(join(release.base,"release-source.json"),JSON.stringify({version:1,source:closure,toolchainIdentity:"f".repeat(64),binary:{name:"repo"}})+"\n");
 });
 const options={binary:release.binary,context:release.context,generation,environment,host,say:()=>{}};
 const expected={sha256:sha(readFileSync(release.binary)),bytes:readFileSync(release.binary).length};
  const {readBuiltArtifactsManifestV1}=await import("../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts"),retained=await readBuiltArtifactsManifestV1(release.base),cut={root:release.root,digest:closure};
 expect(recordedGreenContractsV1(release.binary)).toBeUndefined();
  expect((await publishGreenRepoReleaseV1(options)).published).toBe(false);
  expect(await recordRetainedGreenContractsV1({cut:{...cut,digest:"0".repeat(64)},identity:"toolchain-1",binary:release.binary,retained})).toBe(false);
  expect(await recordRetainedGreenContractsV1({cut,identity:"other",binary:release.binary,retained})).toBe(false);
 expect(recordedGreenContractsV1(release.binary)).toBeUndefined();
  expect(await recordRetainedGreenContractsV1({cut,identity:"toolchain-1",binary:release.binary,retained})).toBe(true);
  const result=await publishGreenRepoReleaseV1(options);
  expect(result.outcome).toBe("published");
 expect(greenReceiptsV1(store,"darwin-arm64").map(row=>row.binary.sha256)).toEqual([expected.sha256]);
});

test("native Green contract worker accepts bounded witnesses and returns exact evidence",()=>{
 const ajv=new Ajv({strict:true});
 const request=ajv.compile(observationSchema),reply=ajv.compile({...observationSchema,$ref:"#/definitions/Reply"});
 const binary=Buffer.concat([Buffer.alloc(observationFixtures.prefixBytes),...contractBytes]);
 const claim={sha256:sha(binary),byteLength:binary.length};
 const input={version:1,frontend:"repo",expected:claim,witnesses:contractBytes.map(bytes=>bytes.toString("base64"))};
 expect(request(input)).toBe(true);
 expect(Buffer.byteLength(JSON.stringify(input))).toBeLessThan(observationSchema.definitions.Worker.const.maximumRequestBytes);
 expect(request({...input,frontend:"../repo"})).toBe(false);
 expect(request({...input,expected:{...claim,sha256:"g".repeat(64)}})).toBe(false);
 expect(reply({version:1,frontend:claim,matches:contractBytes.map(bytes=>binary.includes(bytes))})).toBe(true);
});

for(const fixture of observationFixtures.cases)test(`retained green contract observation: ${fixture.name}`,async()=>{
 const release=machine(directory("store")),binary=Buffer.concat([
  Buffer.alloc(observationFixtures.prefixBytes),
  ...contractBytes.flatMap((bytes,index)=>fixture.omitDocument===index?[]:fixture.mutateDocument===index?[Buffer.from(bytes.toString("utf8").replace(/\S/u,"$& "))]:[bytes]),
 ]);
 writeFileSync(release.binary,binary);
 const expected={sha256:fixture.differentDigest?"0".repeat(64):sha(binary),bytes:binary.length+(fixture.differentSize?1:0)};
 const signal=fixture.cancelled?AbortSignal.abort():undefined;
 expect(await recordGreenContractsV1({root:release.root,binary:release.binary,expected,signal})).toBe(fixture.expected);
 expect(recordedGreenContractsV1(release.binary)!==undefined).toBe(fixture.expected);
});

for(const fixture of observationFixtures.nativeCases)test(`native Green activation: ${fixture.name}`,async()=>{
 const release=machine(directory("store")),binary=Buffer.concat([Buffer.alloc(observationFixtures.prefixBytes),...contractBytes]);
 writeFileSync(release.binary,binary);
 const separate=join(directory("verified-prior"),"repo"),executable=fixture.selfWorker?release.binary:separate;
 if(fixture.linkedWorker)linkSync(release.binary,separate);
 else if(!fixture.selfWorker)writeFileSync(separate,"independently verified");
 const prior={executable,digest:fixture.sameDigest?sha(binary):sha("independently verified"),releaseDigest:"e".repeat(64)};
 const expected={path:fixture.wrongMember?"repo-dispatch":"repo",sha256:sha(binary),bytes:binary.length+(fixture.wrongSize?1:0)};
 const cut={root:release.root,digest:closure},controller=new AbortController(),signal=controller.signal;
 const retained={version:1,kind:"native-repo",name:"repo-release",sourceClosure:fixture.wrongCut?"9".repeat(64):closure,identity:"toolchain-1",artifacts:[expected]} as const;
 const worker=observationSchema.definitions.Worker.const;
 let calls=0;
 expect(await recordRetainedGreenContractsV1({cut,binary:release.binary,identity:"unsigned-toolchain-1",retained,signal,
  selectNative:async()=>{calls++;return undefined;}
 })).toBe(false);
 expect(calls).toBe(0);
 const recorded=await recordRetainedGreenContractsV1({cut,binary:release.binary,identity:retained.identity,retained,signal,
  selectNative:expected=>selectNativeGreenContractReaderV1({prior,qualify:()=>fixture.changedReceipt?{...prior,releaseDigest:"f".repeat(64)}:prior,binary:release.binary,expected,signal},async(command,args,cwd,body)=>{
   calls++;
   expect(command).toBe(realpathSync(separate));
   expect(cwd).toBe(realpathSync(release.base));
   expect(args[0]).toBe(worker.argument);
   if(args[1]===worker.capabilityArgument){
    if(fixture.mutatedWorker)writeFileSync(separate,"changed");
    return fixture.noCapability?undefined:observationSchema.definitions.Capability.const;
   }
   const request=JSON.parse(Buffer.from(body!).toString("utf8"));
   expect(request.expected).toEqual({sha256:expected.sha256,byteLength:expected.bytes});
   expect(request.witnesses).toEqual(contractBytes.map(bytes=>bytes.toString("base64")));
   if(fixture.cancelNative)controller.abort();
   return {version:1,frontend:{sha256:fixture.wrongReply?"0".repeat(64):expected.sha256,byteLength:expected.bytes},matches:contractBytes.map((_bytes,index)=>!fixture.missingWitness||index!==0)};
  }),
 });
 expect(calls).toBe(fixture.calls);
 expect(recorded).toBe(fixture.recorded);
 expect(recordedGreenContractsV1(release.binary)!==undefined).toBe(fixture.recorded);
});

test("the receipt carries the contract digests of the files the binary embeds, and a build that does not embed the checkout's contract files is not published",async()=>{
 const store=directory("store"),one=machine(store);
 expect((await publish(one,"first")).result.published).toBe(true);
 const receipt=greenReceiptsV1(store,"darwin-arm64")[0]!;
 expect(Object.keys(receipt.contracts)).toEqual(GREEN_CONTRACTS_V1.map(row=>row.path));
 const other=machine(directory("store-other"));
 const lines:string[]=[];
 await shareBuiltArtifactsV1({kind:"native-repo",name:P.name,sourceClosure:"9".repeat(64),identity:"toolchain-1",base:other.base,artifacts:["repo","release-source.json"],executables:["repo"],context:other.context,host,say:()=>{},environment},async()=>{writeFileSync(other.binary,"#!/bin/sh\nexit 0\n");writeFileSync(join(other.base,"release-source.json"),JSON.stringify({toolchainIdentity:"f".repeat(64)})+"\n");});
 expect(await recordGreenContractsV1({root:other.root,binary:other.binary})).toBe(false);
 const result=await publishGreenRepoReleaseV1({binary:other.binary,context:other.context,generation,environment,host,say:line=>lines.push(line)});
 expect([result.published,result.reason]).toEqual([false,"the build left no contract record of its source cut for this binary"]);
});

test("a generation built against other contract files than the checkout holds is never adopted: the caller compiles",async()=>{
 const store=directory("store"),one=machine(store);await publish(one,"first");
 const worker=machine(mirror(store)),path=join(worker.root,...GREEN_CONTRACTS_V1[0]!.path.split("/"));
 writeFileSync(path,readFileSync(path,"utf8").replace(/"type"\s*:\s*"object"/u,'"type":"object","x-behaviour":true'));
 const said:string[]=[],result=await adoptGreenRepoReleaseV1({binary:worker.binary,publication:worker.publication,context:worker.context,home:worker.home,environment,host,say:line=>said.push(line),smoke:()=>true});
 expect([result.state,result.reason]).toEqual(["build","incompatible"]);
 expect(existsSync(worker.binary)).toBe(false);
});

test("an install of the source adopt falls back to the newest green generation whose contracts differ and names the predicate that excluded each candidate; every other source still compiles",async()=>{
 const store=directory("store"),one=machine(store);await publish(one,"first");
 const worker=machine(mirror(store)),path=join(worker.root,...GREEN_CONTRACTS_V1[0]!.path.split("/"));
 writeFileSync(path,readFileSync(path,"utf8").replace(/"type"\s*:\s*"object"/u,'"type":"object","x-behaviour":true'));
 const strict:string[]=[],compile=await adoptGreenRepoReleaseV1({binary:worker.binary,publication:worker.publication,context:worker.context,home:worker.home,environment,host,say:line=>strict.push(line),smoke:()=>true,source:P.sourceGreen});
 expect([compile.state,compile.reason]).toEqual(["build","incompatible"]);
 expect(strict.some(line=>/excluded by predicate incompatible \(1 contract file\(s\) differ\)/u.test(line)),strict.join("\n")).toBe(true);
 expect(existsSync(worker.binary)).toBe(false);
  const only=await adoptGreenRepoReleaseV1({binary:worker.binary,publication:worker.publication,context:worker.context,home:worker.home,environment,host,say:()=>{},smoke:()=>true,source:P.sourceGreenOnly});
  expect([only.state,only.reason]).toEqual(["build","incompatible"]);
  expect(()=>requireGreenAdoptionV1(P.sourceGreenOnly,only,{environment,host})).toThrow(/incompatible/u);
  expect(existsSync(worker.binary)).toBe(false);
 const said:string[]=[],result=await adoptGreenRepoReleaseV1({binary:worker.binary,publication:worker.publication,context:worker.context,home:worker.home,environment,host,say:line=>said.push(line),smoke:()=>true,source:P.sourceAdopt});
 expect(result.state).toBe("adopted");
 expect(said.some(line=>/excluded by predicate incompatible/u.test(line))&&said.some(line=>/falling back to the newest green generation of darwin-arm64/u.test(line)),said.join("\n")).toBe(true);
 expect(existsSync(worker.binary)).toBe(true);
 const german:string[]=[],again=machine(mirror(store));writeFileSync(join(again.root,...GREEN_CONTRACTS_V1[0]!.path.split("/")),readFileSync(path));
 await adoptGreenRepoReleaseV1({binary:again.binary,publication:again.publication,context:again.context,home:again.home,environment:{SEMIO_LANGUAGE:"de"},host,say:line=>german.push(line),smoke:()=>true,source:P.sourceAdopt});
 expect(german.some(line=>/durch Prädikat incompatible ausgeschlossen/u.test(line)&&/weiche auf die neueste grüne Generation/u.test(german.join("\n"))),german.join("\n")).toBe(true);
});

test("an install of the source adopt skips an incompatible newest generation and a badly signed older one and adopts the next older valid one",async()=>{
 const store=directory("fallback-signing"),oldest=machine(store),middle=machine(store),newest=machine(store);
 const unfit=join(newest.root,...GREEN_CONTRACTS_V1[0]!.path.split("/"));
 writeFileSync(unfit,readFileSync(unfit,"utf8").replace(/"type"\s*:\s*"object"/u,'"type":"object","x-behaviour":true'));
 const embedded=contractBytes.map((bytes,index)=>index===0?readFileSync(unfit):bytes);
 const buildUnfit=async()=>{writeFileSync(newest.binary,Buffer.concat([Buffer.from("#!/bin/sh\n# incompatible-newest\nexit 0\n"),...embedded]));chmodSync(newest.binary,0o755);writeFileSync(join(newest.base,"release-source.json"),JSON.stringify({version:1,source:"c".repeat(64),toolchainIdentity:"f".repeat(64),binary:{name:"repo"}})+"\n");await recordGreenContractsV1({root:newest.root,binary:newest.binary});};
 const now=Date.now();
 expect((await publish(oldest,"valid-oldest","a".repeat(64),now-3000)).result.published).toBe(true);
 expect((await publish(middle,"bad-signature","b".repeat(64),now-2000)).result.published).toBe(true);
 const last=await publish(newest,"incompatible-newest","c".repeat(64),now-1000,buildUnfit);
 expect(last.result.published,JSON.stringify(last.result)+last.lines.join("\n")).toBe(true);
 const worker=machine(mirror(store)),checked:string[]=[],said:string[]=[];
 const result=await adoptGreenRepoReleaseV1({binary:worker.binary,publication:worker.publication,context:worker.context,home:worker.home,environment,host,say:line=>said.push(line),smoke:()=>true,source:P.sourceAdopt,
  verifyArtifact:base=>{const text=readFileSync(join(base,"repo"),"utf8");checked.push(text.includes("bad-signature")?"bad":text.includes("valid-oldest")?"valid":"other");return !text.includes("bad-signature");}});
 expect(result.state,said.join("\n")).toBe("adopted");
 expect(checked).toEqual(["bad","valid"]);
 expect(readFileSync(worker.binary)).toEqual(readFileSync(oldest.binary));
 expect(readFileSync(worker.binary,"utf8")).not.toContain("bad-signature");
 const every=machine(mirror(store)),differing=join(every.root,...GREEN_CONTRACTS_V1[0]!.path.split("/")),fallbackChecked:string[]=[],fallbackSaid:string[]=[];
 writeFileSync(differing,readFileSync(differing,"utf8").replace(/"type"\s*:\s*"object"/u,'"type":"object","x-other":true'));
 const fallback=await adoptGreenRepoReleaseV1({binary:every.binary,publication:every.publication,context:every.context,home:every.home,environment,host,say:line=>fallbackSaid.push(line),smoke:()=>true,source:P.sourceAdopt,
  verifyArtifact:base=>{const text=readFileSync(join(base,"repo"),"utf8"),kind=text.includes("incompatible-newest")?"newest":text.includes("bad-signature")?"bad":"valid";fallbackChecked.push(kind);return kind==="valid";}});
 expect(fallback.state,fallbackSaid.join("\n")).toBe("adopted");
 expect(fallbackChecked).toEqual(["newest","bad","valid"]);
 expect(fallbackSaid.some(line=>/excluded by predicate incompatible/u.test(line))&&fallbackSaid.some(line=>/falling back to the newest green generation of darwin-arm64/u.test(line)),fallbackSaid.join("\n")).toBe(true);
 expect(readFileSync(every.binary)).toEqual(readFileSync(oldest.binary));
 const compile=machine(mirror(store));writeFileSync(join(compile.root,...GREEN_CONTRACTS_V1[0]!.path.split("/")),readFileSync(differing));
 const strict=await adoptGreenRepoReleaseV1({binary:compile.binary,publication:compile.publication,context:compile.context,home:compile.home,environment,host,say:()=>{},smoke:()=>true,source:P.sourceGreen,verifyArtifact:()=>true});
 expect([strict.state,strict.reason]).toEqual(["build","incompatible"]);
});

test("a stale Cargo tool registry keeps the green binary uninstalled",async()=>{
 const store=directory("store"),publisher=machine(store);
 expect((await publish(publisher,"cargo-tool-registry")).result.published).toBe(true);
 const worker=machine(mirror(store));
 const path=join(worker.root,"🧰️framework","🔨️modules","🏃️process","🧰️tools","🔣️.json");
 const registry=JSON.parse(readFileSync(path,"utf8")) as {tools:{id:string;commands:string[]}[]};
 const cargo=registry.tools.find(tool=>tool.id==="cargo")!;
 expect(cargo.commands).toContain("rustc");
 cargo.commands=cargo.commands.filter(command=>command!=="rustc");
 writeFileSync(path,JSON.stringify(registry));
 const result=await adoptGreenRepoReleaseV1({binary:worker.binary,publication:worker.publication,context:worker.context,home:worker.home,environment,host,smoke:()=>true});
 expect([result.state,result.reason]).toEqual(["build","incompatible"]);
 expect(existsSync(worker.binary)).toBe(false);
});

test("a stale installed generation is replaced by a newer compatible one and never adopted again; with none newer the caller compiles",async()=>{
 const store=directory("store"),one=machine(store);await publish(one,"first",closure,Date.now()-9000);
 const next=machine(store);await publish(next,"second","b".repeat(64),Date.now()-1000);
 const receipts=greenReceiptsV1(store,"darwin-arm64"),newest=receipts[0]!,oldest=receipts[1]!;
 const install=(home:string,binary:string,release:string)=>{const root=join(home,".local","share","semio","repo");mkdirSync(join(root,"g",generation),{recursive:true});writeFileSync(join(root,"current.json"),JSON.stringify({generation,mode:"release",source:"x",version:1}));writeFileSync(join(root,"g",generation,"pair.json"),JSON.stringify({frontend:binary,platform:"darwin",release,version:1}));};
 const stale=machine(mirror(store));install(stale.home,oldest.binary.sha256,oldest.release.sha256);
 const said:string[]=[],healed=await adoptGreenRepoReleaseV1({binary:stale.binary,publication:stale.publication,context:stale.context,home:stale.home,environment,host,say:line=>said.push(line),smoke:()=>true,stale:true});
 expect([healed.state,healed.receipt?.binary.sha256]).toEqual(["adopted",newest.binary.sha256]);
 expect(said[0]).toContain("stale for this checkout");
 const top=machine(mirror(store));install(top.home,newest.binary.sha256,newest.release.sha256);
 const nothing=await adoptGreenRepoReleaseV1({binary:top.binary,publication:top.publication,context:top.context,home:top.home,environment,host,say:()=>{},smoke:()=>true,stale:true});
 expect([nothing.state,nothing.reason]).toEqual(["build","noNewer"]);
 const same=await adoptGreenRepoReleaseV1({binary:top.binary,publication:top.publication,context:top.context,home:top.home,environment,host,say:()=>{},smoke:()=>true});
 expect(same.state).toBe("current");
});

test("a machine without a fleet store owes no publication: the install succeeds locally with the notice",async()=>{
 const one=machine(directory("store")),lines:string[]=[],context=fleetFetchContextV1({},one.root,{storeRoot:undefined,remote:undefined});
 writeFileSync(one.binary,"local build");
 const options={binary:one.binary,context,generation,environment,host,say:(line:string)=>lines.push(line)};
 const result=await publishGreenRepoReleaseV1(options);
 expect([result.published,result.outcome,result.reason]).toEqual([false,"unfleeted","no fleet store"]);
 expect(lines).toEqual(["[green] this machine belongs to no fleet; nothing is published"]);
 await requireGreenPublicationV1(options);
});

test("a receipt whose content was changed after it was signed is never adopted: the machine builds and says badSignature",async()=>{
 const storeOne=directory("store-one"),one=machine(storeOne),{result,lines}=await publish(one,"first");
 expect(result.published,lines.join("\n")).toBe(true);
 const folder=join(storeOne,...P.directory,"darwin-arm64"),file=join(folder,readdirSync(folder).find(name=>name.endsWith(P.receiptSuffix))!);
 const row=JSON.parse(readFileSync(file,"utf8")) as {publisher:string};
 writeFileSync(file,JSON.stringify({...row,publisher:"g1-evil"})+"\n");
 const two=machine(mirror(storeOne)),said:string[]=[];
 const outcome=await adoptGreenRepoReleaseV1({binary:two.binary,publication:two.publication,context:two.context,home:two.home,environment,host,say:line=>said.push(line),smoke:()=>true});
 expect([outcome.state,outcome.reason],said.join("\n")).toEqual(["build","badSignature"]);
 expect(existsSync(two.binary)).toBe(false);
});

test("a Green release restores every attested member and repairs a substituted dispatcher",async()=>{
 const store=directory("split-store"),publisher=machine(store),consumer=machine(store);
 const artifacts=["repo","release-source.json","repo-dispatch"],executables=["repo","repo-dispatch"];
 const dispatcher=join(publisher.base,"repo-dispatch"),dispatcherBytes="separate dispatcher fixture";
 const push=build(publisher,"paired frontend");
 await shareBuiltArtifactsV1({kind:"native-repo",name:P.name,sourceClosure:closure,identity:"toolchain-1",base:publisher.base,artifacts,executables,context:publisher.context,host,say:()=>{},environment},async()=>{
  await push();
  writeFileSync(dispatcher,dispatcherBytes,{mode:0o755});
  const binary=readFileSync(publisher.binary),binding={name:"repo-dispatch",sha256:sha(dispatcherBytes),bytes:Buffer.byteLength(dispatcherBytes)};
  writeFileSync(join(publisher.base,"release-source.json"),JSON.stringify({
   version:1,source:closure,lock:sha("lock"),configuration:sha("configuration"),toolchain:sha("toolchain"),toolchainIdentity:sha("compiler"),
   recipe:sha("recipe"),plan:sha("plan"),observation:sha("observation"),binary:{name:"repo",sha256:sha(binary),bytes:binary.length},dispatcher:binding,
  })+"\n");
 });
 const published=await publishGreenRepoReleaseV1({binary:publisher.binary,context:publisher.context,generation,environment,host,say:()=>{}});
 expect(published.outcome,published.reason).toBe("published");
 const options={binary:consumer.binary,publication:consumer.publication,context:consumer.context,home:consumer.home,environment,host,say:()=>{}};
 const recipient=join(consumer.base,"repo-dispatch");
 const lines:string[]=[],receipt=await adoptGreenRepoReleaseV1({...options,say:line=>lines.push(line)});
 expect(receipt.state,lines.join("\n")).toBe("adopted");
 expect(receipt.receipt?.dispatcher?.sha256).toBe(sha(dispatcherBytes));
 expect(readFileSync(recipient,"utf8")).toBe(dispatcherBytes);
 writeFileSync(recipient,"substitute dispatcher");
 expect((await adoptGreenRepoReleaseV1(options)).state).toBe("adopted");
 expect(readFileSync(recipient,"utf8")).toBe(dispatcherBytes);
});

test("an install of the source adopt takes a green generation or refuses and never compiles; every other source compiles when nothing is adopted",()=>{
 const none={state:"build",reason:"incompatible"} as const,taken={state:"adopted"} as const,here={state:"current"} as const;
 for(const source of[P.sourceGreen,P.sourceHeal,P.sourceLive,P.sourceAdopt])for(const adoption of[taken,here])expect(requireGreenAdoptionV1(source,adoption),source).toBe(true);
 for(const source of[P.sourceGreen,P.sourceHeal,P.sourceLive])expect(requireGreenAdoptionV1(source,none),source).toBe(false);
 expect(()=>requireGreenAdoptionV1(P.sourceAdopt,none,{environment:{SEMIO_LANGUAGE:"en"},host})).toThrow(/no green generation of darwin-arm64 could be adopted \(incompatible\)/u);
 expect(()=>requireGreenAdoptionV1(P.sourceAdopt,none,{environment:{SEMIO_LANGUAGE:"de"},host})).toThrow(/keine grüne Generation von darwin-arm64 ließ sich übernehmen \(incompatible\)/u);
});

test("a cancelled adoption throws instead of falling back to a build, and an expired generation is never adopted",async()=>{
 const store=directory("cancel"),publisher=machine(store);
 expect((await publish(publisher,"cancel",closure,Date.now())).result.published).toBe(true);
 const receiver=machine(mirror(store));
 await expect(adoptGreenRepoReleaseV1({binary:receiver.binary,publication:receiver.publication,context:receiver.context,home:receiver.home,environment,host,say:()=>{},smoke:()=>true,check:()=>{throw Error("cancelled");}})).rejects.toThrow("cancelled");
 expect(existsSync(receiver.binary)).toBe(false);
 const late=machine(mirror(store)),said:string[]=[];
 const expired=await adoptGreenRepoReleaseV1({binary:late.binary,publication:late.publication,context:late.context,home:late.home,environment,host,say:line=>said.push(line),smoke:()=>true,nowMs:Date.now()+P.maximumAgeMilliseconds+60_000});
 expect([expired.state,expired.reason],said.join("\n")).toEqual(["build","tooOld"]);
 expect(existsSync(late.binary)).toBe(false);
});
