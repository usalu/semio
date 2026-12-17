import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { plugin } from "bun";

const target = join(import.meta.dir, "clipboard-apng-v4-package.ts");
let source = await readFile(target, "utf8");
const sha = (text: string) => new Bun.CryptoHasher("sha256").update(text).digest("hex");
assert.equal(sha(source), "625283417edc751281cfb4c24249d394e515dea31c3a20b36fee83328207ff46");

function replace(before: string, after: string) {
  assert.equal(source.split(before).length, 2, "V4 package anchor changed");
  source = source.replace(before, after);
}

replace("'const generation = \"clipboard-apng-v4-release\";'", "'const generation = \"clipboard-apng-v41-release\";'");
replace("'const port = 6196;'", "'const port = 6198;'");
source = source.replaceAll("[CLIPBOARD APNG V4]", "[CLIPBOARD APNG V4.1]");
const start = source.indexOf("const verification=`");
const end = source.indexOf("\nsource=source.slice(0,start)+verification", start);
assert(start >= 0 && end > start);

const verification = String.raw`
const proof=await Bun.file(join(root,generation+"-proof.json")).json();
assert.equal(proof.candidate,"clipboard-apng-v41");
assert.equal(proof.port,port);
assert.equal(resolve(proof.artifact),retained);
assert.equal(resolve(proof.capture),capture);
assert.equal(proof.sourceState,"prepromotion");
const generators=["clipboard-apng-construction-fix.ts","clipboard-apng-v41-candidate.ts","chooser-animated-fault-candidate.ts"].sort();
assert.deepEqual(Object.keys(proof.generatorSha256).sort(),generators);
for(const name of generators) assert.equal(await hash(join(root,"..",name)),proof.generatorSha256[name]);
assert.equal(await hash(join(root,"..","clipboard-apng-v41-inputs.json")),proof.inputManifestSha256);
const v4Path=join(root,"clipboard-apng-v4-release-proof.json"),v4=await Bun.file(v4Path).json();
assert.equal(resolve(proof.v4Proof),resolve(v4Path));
assert.equal(v4.candidate,"clipboard-apng-v4");
assert.equal(v4.port,6196);
assert.equal(v4.receiptSha256,"ca78784e219a3755f0af746f5b088f489c7dd5be9a47a4dc0b4d7889d986f83e");
assert.equal(v4.artifactSha256,"b292155db29a843a989130690b81ebcdf8cd6e2d45d16fb41c4580c9c602758f");
assert.equal(proof.v4ReceiptSha256,v4.receiptSha256);
assert.equal(proof.v4ArtifactSha256,v4.artifactSha256);
assert.equal(await hash(resolve(v4.receipt)),v4.receiptSha256);
assert.equal(await hash(resolve(v4.artifact)),v4.artifactSha256);
const v4Capture=await Bun.file(resolve(v4.capture)).json();
assert.equal(v4Capture.exit.status,0);
assert.equal(v4Capture.receipt.sha256,v4.receiptSha256);
assert.equal(resolve(v4Capture.receipt.path),resolve(v4.receipt));
const rowsOf=(r:any)=>r.inputs.filter((item:any[])=>item[1]==="file").map((item:any[])=>({path:r.strings[item[0]],sha256:item[2]}));
function verifyRows(inputs:any[], rows:any[]) {
  for(const item of rows){
    const hits=inputs.filter(row=>row.path.endsWith("/"+item.path));
    assert.equal(hits.length,1,"compiler source count "+item.path);
    assert.equal(hits[0].sha256,item.sha256,"compiler source identity "+item.path);
  }
}
assert.equal(v4.candidates.length,10);
assert.equal(new Set(v4.candidates.map((row:any)=>row.path)).size,10);
verifyRows(rowsOf(await Bun.file(resolve(v4.receipt)).json()),v4.candidates);
const {buildPasteAnimatedPublication}=await import(join(root,"..","clipboard-animated-publication-candidate.ts"));
const {repairClipboardConstruction}=await import(join(root,"..","clipboard-apng-construction-fix.ts"));
const {buildChooserAnimated}=await import(join(root,"..","chooser-animated-fault-candidate.ts"));
const v4Sources=await buildPasteAnimatedPublication();
for(const [path,value] of v4Sources) assert.equal(digest(value),v4.candidates.find((row:any)=>row.path===path)?.sha256);
const {candidate}=await buildChooserAnimated(repairClipboardConstruction(v4Sources));
assert.equal(candidate.size,4);
const expected=new Map<string,any>(v4.candidates.map((row:any)=>[row.path,row]));
for(const [path,value] of candidate){
  const before=expected.get(path);
  expected.set(path,{path,base:before?.base??await hash(path),sha256:digest(value)});
}
assert.equal(expected.size,11);
assert.equal(proof.candidates.length,11);
assert.equal(new Set(proof.candidates.map((row:any)=>row.path)).size,11);
for(const row of proof.candidates){
  assert.deepEqual(row,expected.get(row.path));
  assert.equal(await hash(row.path),row.base,"live baseline changed "+row.path);
}
const cap=await Bun.file(capture).json();
assert.equal(cap.exit.status,0);
assert(cap.command.includes("build")&&cap.command.includes("wasm32-wasip2")&&cap.command.includes("release")&&cap.command.includes("semio-hub-raster-component"));
assert.equal(cap.receipt.sha256,proof.receiptSha256);
const receiptPath=resolve(cap.receipt.path);
assert.equal(receiptPath,resolve(proof.receipt));
assert.equal(await hash(receiptPath),proof.receiptSha256);
const receipt=await Bun.file(receiptPath).json();
verifyRows(rowsOf(receipt),proof.candidates);
const output=receipt.units.flatMap((unit:any)=>unit.artifacts??[]).filter((entry:any)=>basename(receipt.strings[entry.path])===stem+".wasm");
assert.equal(output.length,1);
assert.match(output[0].sha256??"",/^[0-9a-f]{64}$/);
assert.equal(output[0].sha256,proof.artifactSha256);
assert.equal(await hash(retained),proof.artifactSha256);
const {assertActualStrictDecoderEvidence}=await import(join(root,"..","strict-decoder-evidence.ts"));
console.log("[CLIPBOARD APNG V4.1] independent strict decoder evidence",await assertActualStrictDecoderEvidence());
`;
source=source.slice(0,start)+"const verification="+JSON.stringify(verification)+";"+source.slice(end);
new Bun.Transpiler({loader:"ts"}).transformSync(source);
await plugin({name:"clipboard-apng-v41-package",setup(b){b.onLoad({filter:/clipboard-apng-v4-package[.]ts$/},async a=>({contents:source,loader:"ts",resolveDir:dirname(a.path)}));}});
await import(target);
