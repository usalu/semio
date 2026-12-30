import "./nc-reference-preload.ts";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {plugin} from "bun";

const target=join(import.meta.dirname,"🗑️generated/nc/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️reference/🟦️.integration.test.ts");
plugin({name:"Synthetic prototype descriptor fixture",setup(builder){
 builder.onLoad({filter:/🟦️\.integration\.test\.ts$/u},({path})=>{
  if(path!==target)return;
  const bytes=readFileSync(path);assert.equal(createHash("sha256").update(bytes).digest("hex"),"353f55b10362555aba71ec731443693a6faf4282e217b630652d93fa1b01862a");
  const source=bytes.toString("utf8"),before='json=readFileSync(join(descriptorRoot,"🔣️.json")),pack=readFileSync(join(descriptorRoot,"🛂️.descriptor.semio"))',after='json=Buffer.from(JSON.stringify({...JSON.parse(readFileSync(join(descriptorRoot,"🔣️.json"),"utf8")),executionProtocol:{appChannelVersion:channelPin.channelVersion}})),pack=Buffer.from(encodePackValue(JSON.parse(json.toString("utf8"))))';
  assert.equal(source.split(before).length,2);
  const marker='  const sourcePath="source-fixture.txt"',synthetic='  const fixtureCatalog=join(scratch,"catalog"),projection=JSON.parse(readFileSync(join(catalog,"📇️catalog.json"),"utf8")),cad=projection.sources.find((row:any)=>row.pluginId==="cad");if(!cad)throw Error("Synthetic CAD owner required");projection.entries=[{...projection.entries[0],...cad}];projection.sources=[cad];projection.playgrounds=[];projection.catalogPlaygrounds=[];projection.diagnostics=[];mkdirSync(fixtureCatalog);writeFileSync(join(fixtureCatalog,"📇️catalog.json"),JSON.stringify(projection));process.env.SEMIO_PLUGIN_CATALOG=fixtureCatalog;\n'+marker;
  assert.equal(source.split(marker).length,2);
  return {contents:source.replace(before,after).replace(marker,synthetic).replace('"--catalog",catalog','"--catalog",fixtureCatalog').replace('transpile.profile="prototype";transpile.optimized=[];','transpile.profile="prototype";transpile.optimization="omitted";transpile.optimized=[];'),loader:"ts"};
 });
}});
