import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {chmodSync,copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {adoptPromotedNativeReleaseV1,nativeAdoptionTextV1,nativeAdoptionVerdictV1,nativeReleaseNamesV1,NATIVE_ADOPTION_POLICY_V1,type NativeAdoptionCandidateV1,type NativeAdoptionSigningV1} from "../🟦️.ts";
import {nativeRecordsV1,promoteNativeV1,publishNativeV1,withdrawNativeV1} from "../../../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs";
import {verifyNativeReleaseReceiptV1} from "../../✅️verification/🟨️.mjs";
import {signedReleaseBinaryV1,releaseArtifactSigningV1} from "../../../🔨️build/📦️release/🔏️signed/🟦️.ts";
import {nativeInputsFileV1,type ReadyNativeInputsV1} from "../../../🔨️build/📦️release/🧾️native-inputs/🟦️.ts";
import {readyStubV1} from "../../../🔨️build/📦️release/🧾️native-inputs/🧪️tests/🧰️ready-stub.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`adoption-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const platform=process.platform,names=nativeReleaseNamesV1(platform),target="darwin-aarch64";

test("the adoption rule gives the verdict of every shared row, the Python oracle agrees and every text has both languages",async()=>{
 for(const row of fixture.cases)expect(await nativeAdoptionVerdictV1(row.records as unknown as NativeAdoptionCandidateV1[],async record=>record),row.name).toEqual(row.expect as never);
 const oracle=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️oracle.py")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 for(const row of Object.values(NATIVE_ADOPTION_POLICY_V1.texts))expect(row.en!==row.de&&row.en.length>0).toBe(true);
 const said=nativeAdoptionTextV1("build",{reason:"untrustedPublisher"});
 expect(said).toContain("(the record was not published by the server of this group); this worker compiles locally");
 expect(said).toContain("(der Eintrag wurde nicht vom Server dieser Gruppe veröffentlicht)");
 expect(Object.keys(NATIVE_ADOPTION_POLICY_V1.reasons).sort()).toEqual([...schema.definitions.Reason.enum].sort());
 expect(schema.definitions.Reason.enum).toContain("signing");
});

/** 🏭️ A server release in a scratch store: frontend, dispatcher, the receipt that binds both, the native inputs of the tree and the record that holds them, promoted unless told otherwise. */
const serverRelease=(label:string,tree:string,options:Readonly<{promote?:boolean;nowMs?:number;body?:string;publisher?:string;target?:string}>={})=>{
 const store=temp(label+"-store"),built=temp(label+"-built"),source="5".repeat(64),body=options.body??"server-signed frontend";
 const frontend=join(built,names.binary),dispatcher=join(built,names.dispatcher),receipt=join(built,names.receipt),inputs=join(built,names.inputs);
 writeFileSync(frontend,body);writeFileSync(dispatcher,"server-signed dispatcher");chmodSync(frontend,0o755);chmodSync(dispatcher,0o755);
 const digest=source,facts={version:1,source,lock:digest,configuration:digest,toolchain:digest,toolchainIdentity:digest,recipe:digest,plan:digest,observation:digest,binary:{name:names.binary,sha256:sha(body),bytes:body.length},dispatcher:{name:names.dispatcher,sha256:sha("server-signed dispatcher"),bytes:"server-signed dispatcher".length}};
 writeFileSync(receipt,JSON.stringify(facts)+"\n");
 writeFileSync(inputs,JSON.stringify(readyStubV1.record({root:tree,source,sources:[join(tree,"Cargo.lock"),join(tree,"src","lib.rs")]}))+"\n");
 publishNativeV1(store,frontend,{target:options.target??target,sourceDigest:"7".repeat(64),publisher:options.publisher??"g1-server",nowMs:options.nowMs??1000,release:{receipt,inputs,dispatcher}});
 if(options.promote!==false)promoteNativeV1(store,{target:options.target??target,flight:"dwell:g1-server",nowMs:(options.nowMs??1000)+1});
 return {store,source,body};
};

const workerTree=(label:string)=>{const tree=temp(label+"-tree");mkdirSync(join(tree,"src"));writeFileSync(join(tree,"Cargo.lock"),"lock");writeFileSync(join(tree,"src","lib.rs"),"fn main(){}");return tree;};

/** ✍️ TEST signer standing in for the machine identity: appends a mark of this worker to a verified copy, and proves files by that mark. */
const markedSigning:NativeAdoptionSigningV1={
 sign:async(source,facts,directory)=>{const bytes=readFileSync(source);if(sha(bytes)!==facts.binary.sha256)throw Error("bytes differ from verified compiler observation");const signed=Buffer.concat([bytes,Buffer.from("#worker")]),target=join(directory,"signed-"+facts.binary.name);writeFileSync(target,signed);return {source:target,facts:{...facts,binary:{...facts.binary,sha256:sha(signed),bytes:signed.length}}};},
 verify:()=>(base,files)=>files.every(name=>readFileSync(join(base,name)).toString().endsWith("#worker")),
};

const collect=(directory:string)=>async(files:ReadonlyMap<string,string>,digests:ReadonlyMap<string,string>)=>{for(const [name,path] of files){expect(sha(readFileSync(path)),name).toBe(digests.get(name)!);copyFileSync(path,join(directory,name));}};

test("a worker adopts the promoted release of its tree, signed by itself, with the receipt of the bytes it signed, and builds when its tree differs",async()=>{
 const tree=workerTree("adopt"),{store,source,body}=serverRelease("adopt",tree),output=join(temp("adopt-output"),"release");mkdirSync(output);
 const adopt=(ready:ReadyNativeInputsV1|null=readyStubV1,signing=markedSigning,destination=output)=>adoptPromotedNativeReleaseV1({records:nativeRecordsV1(store,target),server:"g1-server",root:tree,destination,scratch:temp("adopt-scratch"),platform,ready,signing,publish:collect(destination)});
 expect(await adopt(readyStubV1,markedSigning)).toEqual({action:"adopt",sha256:sha(body),reason:null,source});
 const receipt=readFileSync(join(output,names.receipt),"utf8"),signed=readFileSync(join(output,names.binary));
 expect(signed.toString()).toBe(body+"#worker");
 const facts=verifyNativeReleaseReceiptV1(receipt,platform,sha(signed),signed.length);
 expect([facts.source,facts.dispatcher?.sha256]).toEqual([source,sha(readFileSync(join(output,names.dispatcher)))]);
 expect(JSON.parse(readFileSync(nativeInputsFileV1(join(output,names.binary),sha(signed)),"utf8")).source).toBe(source);
 expect((await adopt(null)).reason,"no readiness sidecar, no adoption").toBe("noReadiness");
 expect((await adopt(readyStubV1,{...markedSigning,verify:()=>()=>false},temp("foreign"))).reason,"a signature the pin of this machine does not prove is never accepted").toBe("signing");
 expect((await adopt(readyStubV1,{...markedSigning,verify:()=>undefined},temp("unenrolled"))).reason).toBe("signing");
 expect((await adopt(readyStubV1,{...markedSigning,sign:async()=>{throw Error("Release signing failed");}},temp("unsigned"))).reason).toBe("signing");
 writeFileSync(join(tree,"src","lib.rs"),"fn main(){ changed }");
 expect(await adopt()).toEqual({action:"build",sha256:null,reason:"treeDiffers"});
});

test("a withdrawn, unpromoted or tampered record is never adopted",async()=>{
 const tree=workerTree("refuse");
 const adopt=(store:string)=>adoptPromotedNativeReleaseV1({records:nativeRecordsV1(store,target),server:"g1-server",root:tree,destination:temp("refuse-output"),scratch:temp("refuse-scratch"),platform,ready:readyStubV1,signing:markedSigning,publish:async()=>{}});
 const unpromoted=serverRelease("unpromoted",tree,{promote:false});
 expect((await adopt(unpromoted.store)).reason).toBe("noPromoted");
 const withdrawn=serverRelease("withdrawn",tree);
 withdrawNativeV1(withdrawn.store,{target,sha256:sha(withdrawn.body),reason:"crashes on start",by:"g1-server"});
 expect((await adopt(withdrawn.store)).reason).toBe("noPromoted");
 const tampered=serverRelease("tampered",tree),[row]=nativeRecordsV1(tampered.store,target);
 writeFileSync(join(row!.directory,names.dispatcher),"another dispatcher");
 expect((await adopt(tampered.store)).reason).toBe("receiptRefused");
 const foreign=serverRelease("foreign-inputs",tree),[other]=nativeRecordsV1(foreign.store,target);
 writeFileSync(join(other!.directory,names.inputs),"{}\n");
 expect((await adopt(foreign.store)).reason).toBe("inputsUnreadable");
});

test("the release signing of this machine, switched off, passes the record through its own receipt check unchanged",async()=>{
 const tree=workerTree("real"),{store,body}=serverRelease("real",tree),output=join(temp("real-output"),"release"),environment={...process.env,SEMIO_REPO_SIGNING:"off"};
 const signing:NativeAdoptionSigningV1={sign:(source,facts,directory)=>signedReleaseBinaryV1(source,facts,directory,{environment}),verify:()=>{const selected=releaseArtifactSigningV1({environment});return selected===undefined?undefined:selected.verify??(()=>true);}};
 mkdirSync(output);
 const verdict=await adoptPromotedNativeReleaseV1({records:nativeRecordsV1(store,target),server:"g1-server",root:tree,destination:output,scratch:temp("real-scratch"),platform,ready:readyStubV1,signing,publish:collect(output)});
 expect(verdict.action).toBe("adopt");
 expect(readFileSync(join(output,names.binary),"utf8")).toBe(body);
});

test("an install publishes the members of its release with the generation only when the receipt binds the binary and the recorded inputs name its source cut",async()=>{
 const {nativeReleaseMembersV1}=await import("../../🟦️.ts");
 const generation=temp("members-generation"),output=join(temp("members-output"),"release"),binary=join(generation,names.binary),source="5".repeat(64);
 copyFileSync(["/usr/bin/true","/bin/true"].find(path=>{try{return readFileSync(path).length>0;}catch{return false;}})!,binary);chmodSync(binary,0o755);mkdirSync(output);
 const body=readFileSync(binary);writeFileSync(join(generation,names.dispatcher),"generation dispatcher");chmodSync(join(generation,names.dispatcher),0o755);
 expect(await nativeReleaseMembersV1(binary,undefined)).toBe("no release output");
 expect(await nativeReleaseMembersV1(binary,join(output,names.binary))).toBe("no verified release receipt beside the generation");
 const facts={version:1,source,lock:source,configuration:source,toolchain:source,toolchainIdentity:source,recipe:source,plan:source,observation:source,binary:{name:names.binary,sha256:sha(body),bytes:body.length},dispatcher:{name:names.dispatcher,sha256:sha("generation dispatcher"),bytes:"generation dispatcher".length}};
 writeFileSync(join(generation,names.receipt),JSON.stringify(facts)+"\n");
 expect(await nativeReleaseMembersV1(binary,join(output,names.binary))).toBe("no native inputs recorded for this binary");
 const recorded=nativeInputsFileV1(join(output,names.binary),sha(body));mkdirSync(join(recorded,".."),{recursive:true});
 writeFileSync(recorded,JSON.stringify({version:1,source:"6".repeat(64),inputs:["Cargo.lock"],digest:"7".repeat(64)})+"\n");
 expect(await nativeReleaseMembersV1(binary,join(output,names.binary))).toBe("the native inputs name another source cut than the receipt");
 writeFileSync(recorded,JSON.stringify({version:1,source,inputs:["Cargo.lock"],digest:"7".repeat(64)})+"\n");
 expect(await nativeReleaseMembersV1(binary,join(output,names.binary))).toEqual({receipt:join(generation,names.receipt),inputs:recorded,dispatcher:join(generation,names.dispatcher)});
});

test("bytes a worker published are never adopted, whatever their receipt says, and only the server of the worker's own group is trusted",async()=>{
 const {nativeReleaseOriginV1,nativeReleaseServerV1}=await import("../../🟦️.ts");
 expect(nativeReleaseServerV1({group:"g1"})).toBe("g1-server");
 expect([nativeReleaseOriginV1({originId:"g1-server",group:"g1"}),nativeReleaseOriginV1({originId:"g1-m02",group:"g1"}),nativeReleaseOriginV1({originId:"g2-server",group:"g1"})]).toEqual([true,false,false]);
 const tree=workerTree("foreign"),worker=serverRelease("worker-published",tree,{publisher:"g1-m02"});
 const adopt=(store:string,server:string)=>adoptPromotedNativeReleaseV1({records:nativeRecordsV1(store,target),server,root:tree,destination:temp("foreign-output"),scratch:temp("foreign-scratch"),platform,ready:readyStubV1,signing:markedSigning,publish:async()=>{throw Error("foreign bytes must never be published");}});
 expect(nativeRecordsV1(worker.store,target)[0]!.promoted).toBe(true);
 expect(await adopt(worker.store,"g1-server")).toEqual({action:"build",sha256:null,reason:"untrustedPublisher"});
 const other=serverRelease("other-group",tree,{publisher:"g2-server"});
 expect((await adopt(other.store,"g1-server")).reason,"the server of another group is not trusted").toBe("untrustedPublisher");
});

test("a worker that cannot adopt compiles and says why exactly once, in both languages",async()=>{
 const {adoptPromotedNativeForWorkerV1}=await import("../🟦️.ts"),{targetV1}=await import("../../../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs");
 const workspace=temp("worker"),machine=(storeRoot?:string)=>{mkdirSync(join(workspace,".cache","f"),{recursive:true});writeFileSync(join(workspace,".cache","f","machine.json"),JSON.stringify({originId:"g1-m02",groupId:"g1",...storeRoot===undefined?{}:{storeRoot}}));};
 const run=async(environment:NodeJS.ProcessEnv)=>{const said:string[]=[];const adopted=await adoptPromotedNativeForWorkerV1({workspace,binary:join(workspace,"out","repo"),scratch:temp("worker-scratch"),check:()=>{},say:line=>said.push(line),publish:async()=>{throw Error("never");},environment});return {adopted,said};};
 const environment={PATH:process.env.PATH,HOME:process.env.HOME};
 machine();
 const none=await run(environment);
 expect(none.adopted).toBe(false);expect(none.said).toHaveLength(1);expect(none.said[0]).toContain("this worker has no fleet store");expect(none.said[0]).toContain("dieser Arbeiter hat keinen Flottenspeicher");
 const foreign=serverRelease("worker-store",workerTree("worker-tree"),{publisher:"g1-m03",target:targetV1()});
 machine(foreign.store);
 const refused=await run({...environment,SEMIO_FLEET_STORE_ROOT:foreign.store});
 expect(refused.adopted).toBe(false);expect(refused.said).toHaveLength(1);
 expect(refused.said[0]).toMatch(/^\[repo\] (No promoted native release of the group server can be adopted \((the readiness sidecar offers no digest of native inputs|the record was not published by the server of this group)\)).* \/ \[repo\] Kein befördertes/u);
});
