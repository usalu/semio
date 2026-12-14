import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,rmSync} from "node:fs";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {plugin} from "bun";
import {makeFixtureWorkspaceV1, setFixtureTreeV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🧫️fixtures/🟦️.ts";
import {readSealedPointerV1, sealedEntryOfV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";

const stage = resolve(import.meta.dir,"🗑️generated/recovery-sealed-only");
const fixture = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🧫️fixtures/📜️trampoline.ts";
const digest = value => createHash("sha256").update(value).digest("hex");
if (process.env.SEMIO_RECOVERY_PROBE_CHILD === "1") {
  const update = readFileSync(stage+"/updates.json");
  assert.equal(digest(update),"7fa899344356a6d1419e4ab3fcb3181113e9278e28ce05ded5bfd038975f1cc9");
  const [[relative,live,,postimage]] = JSON.parse(update);
  const original = resolve(relative);
  const data = readFileSync(stage+"/tree/"+relative);
  assert.equal(digest(readFileSync(original)),live);
  assert.equal(digest(data),postimage);
  if (process.env.SEMIO_RECOVERY_PROBE_BASELINE !== "1") {
    plugin({name:"sealed-reclaim-exact",setup(build){
      build.onLoad({filter:/sealed.*trampoline.*\.ts$/u},args=>{
        return {contents:args.path === original ? data.toString() : readFileSync(args.path,"utf8"),loader:"ts"};
      });
    }});
  }
  await import(fixture);
} else {
  const base = resolve(stage,"../rs");
  mkdirSync(base,{recursive:true});
  const first = makeFixtureWorkspaceV1("A",base);
  const cold = makeFixtureWorkspaceV1("A",base);
  const pointer = path => readSealedPointerV1(sealedEntryOfV1(path,"tool/entry.ts"));
  const run = (root,args,background) => {
    const env = {...process.env,FIXTURE_ROOT:root,FIXTURE_PROMOTION:"drift",SEMIO_REPO_SEAL:"sealed",SEMIO_RECOVERY_PROBE_CHILD:"1"};
    if (background) env.SEMIO_CACHE_BACKGROUND = "1";
    else delete env.SEMIO_CACHE_BACKGROUND;
    const run = Bun.spawnSync([process.execPath,fileURLToPath(import.meta.url),...args],{env});
    return {code:run.exitCode,out:run.stdout.toString(),err:run.stderr.toString()};
  };
  try {
    const prime=run(first,["prime"],false); assert.equal(prime.out,"DOOR A prime\n",JSON.stringify(prime));
    const previous = pointer(first).digest;
    setFixtureTreeV1(first,"B");
    const warm = run(first,["cache","gc"],true);
    assert.deepEqual(warm,{code:0,out:"DOOR A cache,gc\n",err:""});
    assert.equal(pointer(first).digest,previous);
    const missing = run(cold,["cache","gc"],true);
    assert.equal(missing.code,75);
    assert.equal(missing.out,"");
    assert.equal(pointer(cold),undefined);
    assert.equal(run(first,["cache","gc"],false).out,"DOOR B cache,gc\n");
    console.log("Automatic cache GC served the existing seal, did not bootstrap a missing seal, and foreground GC could still promote.");
  } finally {
    for (const root of [first,cold]) rmSync(root,{recursive:true,force:true});
  }
}
