import assert from "node:assert/strict";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { repairedSuccessorSourceLayersV1 } from "./bim-repaired-release-layers.ts";

const folder=import.meta.dirname;
const generated=join(folder,"🗑️generated");
const schema="semio.bim.source-layer-review/v1";
const baselinePin="3aba34a32a517d69ef4d679bf80949d0ff6c972d48c6bf3d250f18808e1f13fd";
const parentPin="17ade4d3c664462a8b354bb7fdbbac713db0387dbea157f6740a11ef9ef6de18";
const frozenPin="94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const digest=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
type Row=Readonly<{stage:string;path:string;before:string|null;after:string;source:string}>;
type Review=Readonly<{schema:string;changes:readonly Row[];baseReviewSha256?:string}>;

async function pinned(location:string,pin:string) {
  assert.match(pin,/^[a-f0-9]{64}$/);
  assert.ok((await lstat(location)).isFile(),location);
  const bytes=await readFile(location);
  assert.equal(digest(bytes),pin,location);
  return bytes;
}

async function readReview(location:string,pin:string):Promise<Review> {
  const review=JSON.parse((await pinned(location,pin)).toString("utf8")) as Review;
  assert.equal(review.schema,schema);
  return review;
}

async function publish(location:string,bytes:Uint8Array) {
  const temp=await mkdtemp(join(dirname(location),"store-"));
  try {
    const file=join(temp,"x");
    await writeFile(file,bytes,{flag:"wx"});
    try { await link(file,location); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code!=="EEXIST") throw error;
      await pinned(location,digest(bytes));
    }
  } finally { await rm(temp,{recursive:true,force:true}); }
}


const canvas="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/";
const expected=["👆️pointer-lane/🟦️.ts","🗂️layers-session/🟦️.ts","🧪️tests/🖱️gesture-sample-lane/🟦️.ts","🧪️tests/🧫️fixtures/select-excursion.json","🧪️tests/🧫️fixtures/select-excursion.schema.json"].map(path=>canvas+path);

/** 🖱️ Combines independently verified input repairs without substituting existing reviewed source. */
export async function composeBimInputReleaseV1(stageName:string,stagePin:string) {
  assert.match(stageName,/^bim-select-excursion-stage(?:-v[0-9]+)?$/);
  const dir=join(generated,stageName);
  const layers=repairedSuccessorSourceLayersV1(folder,parentPin);
  const [parent,stage,frozen,other]=await Promise.all([
    readReview(join(generated,"bim-picked-import-cancel-"+parentPin.slice(0,20)+".json"),parentPin),
    readReview(join(dir,"review.json"),stagePin),
    pinned(layers[0]!.output,frozenPin).then(raw=>JSON.parse(raw.toString("utf8")) as {root:string}),
    Promise.all([...layers.slice(1,5),layers[6]!].map(layer=>readReview(layer.review,layer.reviewPin))),
  ]);
  assert.equal(parent.changes.length,211);
  assert.equal(stage.baseReviewSha256,baselinePin);
  assert.deepEqual(stage.changes.map(row=>row.path).sort(),[...expected].sort());
  const occupied=new Set([parent,...other].flatMap(review=>review.changes.map(row=>row.path)));
  const added=await Promise.all(stage.changes.map(async row=>{
    assert.ok(row.stage==="host"&&row.source==="object"&&!occupied.has(row.path),row.path);
    assert.ok(Buffer.byteLength(resolve(row.path))<=256,row.path);
    const preimage=join(frozen.root,row.path);
    if(row.before===null) await assert.rejects(lstat(preimage),{code:"ENOENT"});
    else await pinned(preimage,row.before);
    return {row,bytes:await pinned(join(dir,row.after),row.after)};
  }));
  const changes=[...parent.changes,...stage.changes];
  assert.equal(new Set(changes.map(row=>row.path)).size,216);
  const serialized=Buffer.from(JSON.stringify({schema,changes})+"\n");
  const pin=digest(serialized);
  const output="bim-input-release-"+pin.slice(0,20)+".json";
  await Promise.all(added.map(({row,bytes})=>publish(join(generated,"sheet-objects",row.after),bytes)));
  await publish(join(generated,output),serialized);
  return {pin,output,paths:changes.length,prior:parentPin,stagePin};
}

if(import.meta.main) {
  const [name,pin,extra]=Bun.argv.slice(2);
  assert.ok(name&&pin&&!extra);
  console.log(JSON.stringify(await composeBimInputReleaseV1(name,pin)));
}
