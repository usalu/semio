import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {copyFile,cp,mkdir,readFile,rename,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";

const ticket=import.meta.dirname,generated=join(ticket,"🗑️generated"),prior=join(generated,"q4"),stage=join(generated,"q7"),scratch=join(generated,"q7-assembly");
const sha=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const actor="🧰️framework/🔨️modules/🎭️actor/📮️shard-client",implementation=actor+"/🪪️exact-activation/🟦️.ts",tests=actor+"/🧪️tests/🪪️concurrent-activation";
const manifest=await readFile(join(prior,"stage.json"));
const priorDigest=sha(manifest);
assert.equal(priorDigest,"bbfa68556e85b150f75813294945b37b9b9baf50c72d19167a54c193e843f8ce");
const base=JSON.parse(manifest.toString("utf8"));
assert.equal(base.id,"q4");
let source=await readFile(join(prior,"blob",base.blobs[implementation]),"utf8");
assert.equal(sha(source),base.blobs[implementation]);
const oldCleanup="if (!hadRoute && this.state.actorShard.get(actorId) === slot.index) { this.state.actorShard.delete(actorId); slot.actorIds.delete(actorId); }";
assert.equal(source.split(oldCleanup).length,4);
source=source.replaceAll(oldCleanup,"if (!hadRoute) this.dropRoute(actorId, slot);");
const setup='        if (this.state.activationGeneration >= 0xffffffffffffffffn) throw new Error("actor-close.activation-generation-exhausted");';
assert.equal(source.split(setup).length,2);
source=source.replace(setup,'        if (!slot.available || this.state.shards[slot.index] !== slot || this.state.actorShard.get(actorId) !== slot.index) throw new Error("actor-close.activation-route-changed");\n'+setup);
const owner="  private async returnUnposted";
assert.equal(source.split(owner).length,2);
source=source.replace(owner,`  private dropRoute(actorId: string, slot: ShardSlot): void {
    if (this.state.shards[slot.index] !== slot || this.state.actorShard.get(actorId) !== slot.index) return;
    this.state.actorShard.delete(actorId);
    slot.actorIds.delete(actorId);
  }

`+owner);
const disposal="      const slot = pending.slot;\n      if (slot && this.state.actorShard.get(actorId) === slot.index) { slot.actorIds.delete(actorId); this.state.actorShard.delete(actorId); }";
assert.equal(source.split(disposal).length,2);
source=source.replace(disposal,"      const route = this.state.actorShard.get(actorId);\n      const slot = route === undefined ? undefined : this.state.shards[route];\n      if (slot) this.dropRoute(actorId, slot);");
for(const line of ["; slot?: ShardSlot","      pending.slot = slot;\n"]){assert(source.includes(line));source=source.replaceAll(line,"")}
const test=await readFile(join(ticket,"opening-route.test.ts"),"utf8");
const mounted=test.replaceAll("../../../../../../../"+actor+"/","../../");
assert.notEqual(mounted,test);
const fixture=await readFile(join(ticket,"opening-route-cases.json"));
const testIndex=tests+"/🟦️.test.ts",testIndexHash=base.blobs[testIndex];
const index=await readFile(join(prior,"blob",testIndexHash),"utf8");
assert.equal(sha(index),testIndexHash);
assert(index.startsWith('import "./opening-admission.test.ts";\n'));
assert.equal(index.split("const slot={index:0,actorIds:").length,2);
const mountedIndex='import "./opening-route.test.ts";\n'+index.replace("const slot={index:0,actorIds:","const slot={index:0,available:true,actorIds:");
await mkdir(scratch,{mode:0o700});
await mkdir(join(scratch,"blob"),{mode:0o700});
await cp(join(prior,"base"),join(scratch,"base"),{recursive:true,errorOnExist:true,force:false});
const retained=new Set(Object.entries(base.blobs).filter(([path])=>path!==implementation&&path!==testIndex).map(([,hash])=>String(hash)));
for(const hash of retained)await copyFile(join(prior,"blob",hash),join(scratch,"blob",hash));
const changes=[[implementation,source],[testIndex,mountedIndex],[tests+"/opening-route.test.ts",mounted],[tests+"/opening-route-cases.json",fixture]] as const;
for(const [path,bytes] of changes){
 assert(resolve(path).length<=256,path);
 const hash=sha(bytes);
 if(!Object.hasOwn(base.bases,path))base.bases[path]=null;
 base.blobs[path]=hash;
 await writeFile(join(scratch,"blob",hash),bytes,{flag:"wx",mode:0o644});
}
base.id="q7";
base.title="Retire delayed Original admission when its exact worker route changes";
const bytes=JSON.stringify(base,null,2)+"\n";
await writeFile(join(scratch,"stage.json"),bytes,{flag:"wx",mode:0o644});
await rename(scratch,stage);
const preload=await readFile(join(ticket,"opening-q4-preload.ts"),"utf8");
assert(preload.includes(priorDigest));
await writeFile(join(ticket,"opening-q7-preload.ts"),preload.replaceAll(priorDigest,sha(bytes)).replaceAll("q4","q7")
 .replace('path.endsWith("/opening-admission.test.ts")','path.endsWith("/opening-admission.test.ts")||path.endsWith("/opening-route.test.ts")')
 .replace('"opening-admission-cases.json"]','"opening-admission-cases.json","opening-route-cases.json"]')
 .replace(`if(fixture)mapped=mapped.replace('import fixture from "./'+name+'";',"const fixture="+fixture.trim()+";")`,
  `if(fixture){const literal="const fixture="+fixture.trim()+";",specifier='import fixture from "./'+name+'"';mapped=mapped.replace(specifier+";",literal).replace(specifier+' with {type:"json"};',literal)}`),{flag:"wx",mode:0o644});
console.log(JSON.stringify({stage:base.id,manifest:sha(bytes),entries:Object.keys(base.blobs).length,source:sha(source)}));
