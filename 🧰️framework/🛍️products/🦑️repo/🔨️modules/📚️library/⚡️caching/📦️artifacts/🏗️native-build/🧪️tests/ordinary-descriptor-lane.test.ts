import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,realpathSync,writeFileSync,rmSync,symlinkSync,readFileSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import {Database} from "bun:sqlite";
import fixture from "./ordinary-descriptor-lane.json";
import {withOrdinaryDescriptorLaneV1,requireOrdinaryDescriptorLaneV1} from "../📸️ordinary-lane/🟦️.ts";
import {descriptorEmitterLaneManifestV1} from "../🟦️.ts";

test("ordinary descriptor lane borrows exact held custody and expires",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket artifacts required");const box=realpathSync(mkdtempSync(join(output,"lane-custody-"))),root=join(box,"w"),old=process.env.SEMIO_LAND_CACHE;process.env.SEMIO_LAND_CACHE=join(box,"cache");mkdirSync(root);writeFileSync(join(root,"Cargo.toml"),fixture.first);
 const framework=resolve("🧰️framework/🔨️modules/🏃️process"),library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),{captureCheckoutSnapshotV1}=await import(join(framework,"🏗️build/📸️checkout-snapshot/🟦️.ts")),routing=await import("@semio-tech/process/routing"),{createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts"));
 try{
  const a=await captureCheckoutSnapshotV1({workspace:root,entries:["Cargo.toml"]});writeFileSync(join(root,"Cargo.toml"),fixture.second);const b=await captureCheckoutSnapshotV1({workspace:root,entries:["Cargo.toml"]});writeFileSync(join(root,"Cargo.toml"),fixture.live);
  const caps=createNativeBuildCallerCapabilitiesV1(root,["run","fixture:component"],"nx",{SEMIO_BUILD_MODE:"prototype"}),db=new Database(":memory:");expect((db.query("select ? != ? as differs").get(fixture.first,fixture.live) as {differs:number}).differs).toBe(1);db.close();let expired:unknown;const lanes:string[]=[];
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:descriptor-lane",maximumElapsedMilliseconds:20000},caps,Date.now()),async invocation=>{
   const control=routing.createIssuedResourceControlV1(invocation,"descriptor-lane",0),child=routing.createRequestedIssuedResourceControlV1(control,0);
   for(const snapshot of [a,b])await withOrdinaryDescriptorLaneV1(root,snapshot.root,snapshot.digest,invocation,control,async token=>{expired=token;expect(requireOrdinaryDescriptorLaneV1(invocation,token,child)).toEqual({sourceRoot:snapshot.root,sourceDigest:snapshot.digest});expect(()=>requireOrdinaryDescriptorLaneV1(invocation,{},child)).toThrow();expect(()=>requireOrdinaryDescriptorLaneV1({} as never,token,child)).toThrow();lanes.push(descriptorEmitterLaneManifestV1(root,snapshot.root,join(snapshot.root,"Cargo.toml"),token,invocation,child,requireOrdinaryDescriptorLaneV1));});
   const oracle=new Database(":memory:"),expected=(oracle.query("select ?1 || ?2 as lane, ?3 != ?4 as drift").get(root,sep+"Cargo.toml",fixture.first,fixture.live) as {lane:string;drift:number});expect(expected.drift).toBe(1);expect(lanes).toEqual([expected.lane,expected.lane]);oracle.close();expect(()=>requireOrdinaryDescriptorLaneV1(invocation,expired,control)).toThrow();
   await withOrdinaryDescriptorLaneV1(root,a.root,a.digest,invocation,control,async token=>{
    const sibling=routing.createIssuedResourceControlV1(invocation,"other",0);expect(()=>requireOrdinaryDescriptorLaneV1(invocation,token,sibling)).toThrow();
    await routing.withRequestedIssuedResourceControlV1(control,0,async first=>routing.withRequestedIssuedResourceControlV1(first,0,async second=>{expect(requireOrdinaryDescriptorLaneV1(invocation,token,second)).toEqual({sourceRoot:a.root,sourceDigest:a.digest});}));
    expect(()=>descriptorEmitterLaneManifestV1(root,b.root,join(b.root,"Cargo.toml"),token,invocation,child,requireOrdinaryDescriptorLaneV1)).toThrow();
   });
   await expect(withOrdinaryDescriptorLaneV1(root,a.root,b.digest,invocation,control,async()=>{})).rejects.toThrow();await expect(withOrdinaryDescriptorLaneV1(root,root,a.digest,invocation,control,async()=>{})).rejects.toThrow();
   const alias=join(box,"alias");symlinkSync(a.root,alias,"dir");await expect(withOrdinaryDescriptorLaneV1(root,alias,a.digest,invocation,control,async()=>{})).rejects.toThrow();
   let failed:unknown;await expect(withOrdinaryDescriptorLaneV1(root,a.root,a.digest,invocation,control,async token=>{failed=token;throw Error("fixture failure");})).rejects.toThrow("fixture failure");expect(()=>requireOrdinaryDescriptorLaneV1(invocation,failed,control)).toThrow();
   const abort=new AbortController(),cancelled=routing.createIssuedResourceControlV1(invocation,"cancelled",0,abort.signal);await expect(withOrdinaryDescriptorLaneV1(root,a.root,a.digest,invocation,cancelled,async token=>{abort.abort();expect(()=>requireOrdinaryDescriptorLaneV1(invocation,token,cancelled)).toThrow();})).rejects.toThrow();
  });
 }finally{if(old===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=old;rmSync(box,{recursive:true,force:true});}
},30000);


test("ordinary authorization reaches only lane identity",()=>{
 const native=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),emitter=readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts"),"utf8"),driver=readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts"),"utf8");
 expect(driver).toContain("snapshotDigest:proof.digest");expect(driver).toContain("withOrdinaryDescriptorLaneV1(repoRoot,sourceRoot,options.snapshotDigest,options.invocation,options.control,ensure)");expect(emitter).toContain("buildDescriptorEmitterV1(workspace,invocation,phase(),publishing,release,sourceRoot,descriptorLaneOrdinary)");expect(emitter).toContain('buildRepositoryCargoArtifacts(join(sourceRoot,DESCRIPTOR_EMITTER_MANIFEST_V1)');
 expect(native).toContain('options.producer!=="descriptor-emitter"||options.liveSourceOrigin!==undefined||options.descriptorLaneCut!==undefined');expect(native.match(/manifest:lanePath/g)?.length).toBe(2);expect(native).toContain("{ordinarySourceCut:options.artifactLaneOrdinary}");expect(native).toContain('options.producer!=="artifact"||options.liveSourceOrigin!==undefined||options.descriptorLaneCut!==undefined||options.descriptorLaneOrdinary!==undefined||options.releaseSourceCut!==undefined||options.artifactSourceCut!==undefined');expect(native).toContain("withCargoArtifactPlanV1(path,args");expect(native).toContain("publishedCargoArtifactDirectoryV1(store.storage.backing.root,identityPath,policy.mode)");
});

test("prepared descriptor prewait and acquisition use the same held cut",()=>{
 const native=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),db=new Database(":memory:");
 try{
  const actual=[...native.matchAll(/\b(awaitCompilerProductLaneV1|withRepositoryCompilerStoreProductV1)\([^\n]*?\{manifest:lanePath,[^\n]*?\.\.\.heldLane/g)].map(match=>match[1]);
  const expected=db.query<{value:string},[string]>("select value from json_each(?1) order by key").all(JSON.stringify(fixture.preparedLaneConsumers)).map(row=>row.value);
  expect(db.query<{count:number},[string]>("select count(distinct value) as count from json_each(?1)").get(JSON.stringify(expected))!.count).toBe(2);
  expect(actual).toEqual(expected);
  expect(native).toContain("sourceCut:options.descriptorLaneCut");
 }finally{db.close();}
});

test("playground run source threads its ordinary lane into the transpiler and the descriptor emitter",()=>{
 const playground=readFileSync(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts"),"utf8");
 expect(playground).toContain("withOrdinaryDescriptorLaneV1(workspace, source.root, source.digest, invocation, control, lane => ensureNativeTranspileV1(workspace, invocation, control, process.env, source.root, undefined, lane))");
 expect(playground).toContain("withOrdinaryDescriptorLaneV1(workspace, source.root, source.digest, invocation, control, lane => buildDescriptorEmitterV1(workspace, invocation, control, undefined, undefined, source.root, lane))");
});
