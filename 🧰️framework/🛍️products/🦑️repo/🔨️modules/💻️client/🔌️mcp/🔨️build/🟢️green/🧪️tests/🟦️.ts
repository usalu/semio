import {afterAll,expect,test} from "bun:test";
import {chmodSync,cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fleetFetchContextV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {syncFleetIdentityV1} from "../../../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {shareBuiltArtifactsV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1 as P,greenReceiptsV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {GREEN_CONTRACTS_V1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {dirname} from "node:path";
import {adoptGreenRepoReleaseV1,greenInstalledV1,publishGreenRepoReleaseV1,recordedGreenContractsV1,recordGreenContractsV1,requireGreenAdoptionV1,requireGreenPublicationV1} from "../🟦️.ts";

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
 mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});cpSync(join(template,".cache","f","identity","registration.json"),join(store,"v1","origins","g1-m01","fleet-auth.json"));
 const base=join(root,"out");mkdirSync(base,{recursive:true});
 return {root,base,binary:join(base,"repo"),home:directory("home"),publication:{owner:"green-adoption-test",leaseDirectory:join(root,".cache","f","leases")},context:fleetFetchContextV1({},root,{storeRoot:store,remote:undefined})};
};
const mirror=(from:string)=>{const to=directory("store-mirror");cpSync(from,to,{recursive:true});return to;};
const host={platform:"darwin",arch:"arm64"},environment={SEMIO_LANGUAGE:"en"},closure="a".repeat(64),generation="d".repeat(64);
const sha=(text:string|Buffer)=>createHash("sha256").update(text).digest("hex");
const build=(m:ReturnType<typeof machine>,body:string,source=closure)=>async()=>{writeFileSync(m.binary,Buffer.concat([Buffer.from(`#!/bin/sh\n# ${body}\nexit 0\n`),...contractBytes]));chmodSync(m.binary,0o755);writeFileSync(join(m.base,"release-source.json"),JSON.stringify({version:1,source,toolchainIdentity:"f".repeat(64),binary:{name:"repo"}})+"\n");await recordGreenContractsV1({root:m.root,binary:m.binary});};
const publish=async(m:ReturnType<typeof machine>,body:string,source=closure,nowMs=Date.now())=>{
 await shareBuiltArtifactsV1({kind:"native-repo",name:P.name,sourceClosure:source,identity:"toolchain-1",base:m.base,artifacts:["repo","release-source.json"],executables:["repo"],context:m.context,host,say:()=>{},environment},build(m,body,source));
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
 await requireGreenPublicationV1({binary:two.binary,context:two.context,generation,environment,host,say:()=>{}});
 rmSync(join(two.root,P.contractsDirectory),{recursive:true,force:true});
 expect(said.some(line=>line.includes("installing the green generation"))).toBe(true);
 const again=await adoptGreenRepoReleaseV1({binary:two.binary,publication:two.publication,context:two.context,home:two.home,environment,host,say:()=>{},smoke:()=>{throw Error("a payload that is already here is not smoked again");}});
 expect(again.state).toBe("adopted");
 expect(recordedGreenContractsV1(two.binary)).toEqual(receipt.contracts);
 await requireGreenPublicationV1({binary:two.binary,context:two.context,generation,environment,host,say:()=>{}});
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
