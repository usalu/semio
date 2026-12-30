import "./nb-reference-preload.ts";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {plugin} from "bun";
import {mock} from "bun:test";

const catalogView=await import("@semio-tech/plugin-registry/catalog-view");
mock.module("@semio-tech/plugin-registry/catalog-view",()=>({...catalogView,runtimeCatalogBuildInventoryV1:()=>({plugins:[{pluginId:"trinity",cratePath:"🌎️hub/🧩️compositions/🔱️trinity/🧩️component/📦️packages/🦀️rust",directoryName:"🔱️trinity"}],extensions:[]})}));

const target=join(import.meta.dirname,"🗑️generated/nb/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️reference/🟦️.integration.test.ts");
plugin({name:"Synthetic descriptor fixture",setup(builder){
 builder.onLoad({filter:/🟦️\.integration\.test\.ts$/u},({path})=>{
  if(path!==target)return;
  const bytes=readFileSync(path);assert.equal(createHash("sha256").update(bytes).digest("hex"),"526811478493298616ccf106e3359a7cbda415fd265cd525b2957e336a27d88f");
  const source=bytes.toString("utf8"),before='pack=readFileSync(join(descriptor,"🛂️.descriptor.semio"))',after='pack=Buffer.from(encodePackValue(JSON.parse(json.toString("utf8"))))';
  assert.equal(source.split(before).length,2);
  const jsonBefore='json=readFileSync(join(descriptor,"🔣️.json"))',jsonAfter='json=Buffer.from(JSON.stringify({...JSON.parse(readFileSync(join(descriptor,"🔣️.json"),"utf8")),executionProtocol:{appChannelVersion:channelPin.channelVersion}}))';
  assert.equal(source.split(jsonBefore).length,2);
  const marker='test("issued release reference exports',index=source.indexOf(marker);assert(index>=0);
  const prior='const priorCatalog=process.env.SEMIO_PLUGIN_CATALOG,priorMode=process.env.SEMIO_BUILD_MODE;',replacement='const priorCache=process.env.SEMIO_LAND_CACHE;process.env.SEMIO_LAND_CACHE=join(repository.root,".cache/snapshot-test");'+prior;
  const cleanup='}finally{if(priorCatalog===undefined)',cleanupAfter='}finally{if(priorCache===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=priorCache;if(priorCatalog===undefined)';
  let tail=source.slice(index);assert.equal(tail.split(prior).length,2);assert.equal(tail.split(cleanup).length,2);tail=tail.replace(prior,replacement).replace(cleanup,cleanupAfter);
  const adjusted=(source.slice(0,index)+tail).replace(before,after).replace(jsonBefore,jsonAfter);
  return {contents:'import {encodePackValue} from '+JSON.stringify(join(process.cwd(),"🧰️framework/🔨️modules/🎁️packs/🟦️.ts"))+';\nimport channelPin from '+JSON.stringify(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json"))+' with {type:"json"};\n'+adjusted,loader:"ts"};
 });
}});
