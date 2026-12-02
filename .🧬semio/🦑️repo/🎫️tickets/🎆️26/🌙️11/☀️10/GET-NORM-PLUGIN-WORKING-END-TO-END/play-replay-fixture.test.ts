import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import fixture from "./play-replay-fixture.json" with {type:"json"};
import schema from "./play-replay-fixture.schema.json" with {type:"json"};
const root=process.cwd(),ticket=import.meta.dir,storage=join(ticket,"🗑️generated");
const sources=await import(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts"));
const receipts=await import(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts"));
const activation=await import(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts"));
const instances=await import(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts"));
const identity=await import(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts"));
const write=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
for (const name of fixture.profiles) test(`${name} snapshot source verdict and private instance copies preserve separate inputs`,async()=>{
 const profile=receipts.componentProfileV1(name);
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const oracle=spawnSync("python3",[join(ticket,"play-replay-oracle.py")],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status).toBe(0);const expected=JSON.parse(oracle.stdout);
 mkdirSync(storage,{recursive:true});const dir=mkdtempSync(join(storage,"replay-proof-")),snapshot=join(dir,"a"),live=join(dir,"b"),shared=join(dir,"shared"),module=join(shared,fixture.directoryName),instance=join(dir,"instance");
 try{
  write(join(snapshot,fixture.sourcePath),fixture.snapshotText);write(join(live,fixture.sourcePath),fixture.liveText);
  expect(sources.liveSourceSha256V1(snapshot,fixture.sourcePath)).toBe(expected.snapshot_sha256);expect(sources.liveSourceSha256V1(live,fixture.sourcePath)).toBe(expected.live_sha256);expect(expected.different).toBe(true);
  const list=sources.componentSourcesV1([[fixture.sourcePath,expected.snapshot_sha256]]);
  const receipt={schema:"semio.plugin.component-receipt/v1",pluginId:fixture.componentId,packageId:"semio:demo",profile,target:"wasm32-wasip2",wasmSha256:"1".repeat(64),wasmBytes:8,semanticDescriptorSha256:"2".repeat(64),toolchain:"rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)",sourceTreeDigest:list.sourceTreeDigest,provenanceSha256:"4".repeat(64)} as const;
  write(join(module,sources.COMPONENT_SOURCES_FILE),sources.encodeComponentSourcesV1(list));write(join(module,receipts.COMPONENT_RECEIPT_FILE),receipts.encodeComponentReceiptV1(receipt));write(join(module,"🌉️bridge.js"),fixture.bridge);
  expect(sources.readComponentSourceVerdictV1(module,snapshot)).toEqual({kind:"current"});expect(sources.readComponentSourceVerdictV1(module,live).kind).toBe("stale");
  const unbound=sources.componentSourcesV1([[fixture.sourcePath,expected.live_sha256]]);write(join(module,sources.COMPONENT_SOURCES_FILE),sources.encodeComponentSourcesV1(unbound));expect(sources.readComponentSourceVerdictV1(module,snapshot)).toEqual({kind:"unattested",reason:"sources-unbound"});write(join(module,sources.COMPONENT_SOURCES_FILE),sources.encodeComponentSourcesV1(list));
  const original=await identity.activationComponentDigestV1(module),prior=activation.nextActivationReceipt("demo",profile,[{pluginId:fixture.componentId,artifactSha256:original}],undefined,1);
  const layout={owner:"fixture",ownerKey:"fixture",variant:"demo",profile,root:instance,lease:join(instance,"lease"),modules:join(instance,"modules"),activation:join(instance,"activation"),extensions:join(instance,"extensions")};
  await instances.seedServeInstanceV1(layout,{sourceModuleRoot:shared,sourceReceipt:prior,directoryName:()=>fixture.directoryName});
  expect(activation.readActivationReceipt(layout.activation).profile).toBe(profile);
  expect(await identity.activationComponentDigestV1(join(layout.modules,fixture.directoryName))).toBe(original);expect(readFileSync(join(layout.modules,fixture.directoryName,"🌉️bridge.js"),"utf8")).toBe(fixture.bridge);
  write(join(module,"🌉️bridge.js"),fixture.substitutedBridge);expect(await identity.activationComponentDigestV1(module)).not.toBe(original);expect(await identity.activationComponentDigestV1(join(layout.modules,fixture.directoryName))).toBe(original);
  rmSync(join(snapshot,fixture.sourcePath));expect(sources.readComponentSourceVerdictV1(module,snapshot).kind).toBe("stale");expect(existsSync(join(live,fixture.sourcePath))).toBe(true);
 }finally{rmSync(dir,{recursive:true,force:true});}
});
