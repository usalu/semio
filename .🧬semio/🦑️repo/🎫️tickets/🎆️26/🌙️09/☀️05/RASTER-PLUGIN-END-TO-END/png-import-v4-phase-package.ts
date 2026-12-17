import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { plugin } from "bun";

const root = import.meta.dir;
const target = join(root, "aligned16-v3-package.ts");
let source = await readFile(target, "utf8");
const sha = (text:string) => new Bun.CryptoHasher("sha256").update(text).digest("hex");
assert.equal(sha(source), "9851cc084684505b13092ea5380eea8b384fdbeb52aa814612e1a11ef84feffa", "V3 package source drift");
function once(a:string,b:string) {
  assert.equal(source.split(a).length,2,"Package anchor drift");
  source=source.replace(a,b);
}
once('const generation = "aligned16-v3-release";','const generation = "png-import-v4-phases-release";');
once('const port = 6195;','const port = 6197;');
source=source.replaceAll("[ALIGNED16 V3]","[PNG IMPORT PHASES]");
const start=source.indexOf('const proof = await Bun.file(');
const end=source.indexOf('\nawait run(["capacity", "run", "--memory=1152"',start);
assert(start>=0&&end>start,"Proof boundary drift");
const verification=`
await run(["tools","exec","--light","bun","--",join(root,"..","png-import-v4-phase-stage.ts"),"--strict-check"]);
const proof=await Bun.file(join(root,generation+"-proof.json")).json();
assert.equal(proof.candidate,"png-import-v4-phases");assert.equal(proof.port,port);
assert.equal(proof.diagnosticOptIn,"SEMIO_RUNTIME_DIAGNOSTICS=1 before guest instantiation");
assert.equal(resolve(proof.artifact),retained);assert.equal(resolve(proof.capture),capture);
assert.equal(proof.candidates.length,11);assert.equal(new Set(proof.candidates.map((row:any)=>row.path)).size,11);
const v4=await Bun.file(join(root,"clipboard-apng-v4-release-proof.json")).json();
assert.equal(proof.v4ReceiptSha256,v4.receiptSha256);assert.equal(proof.v4ArtifactSha256,v4.artifactSha256);
for(const row of v4.candidates){const actual=proof.candidates.find((item:any)=>item.path===row.path);assert(actual&&actual.sha256===row.sha256,"V4 candidate mismatch");}
const {path:phasePath,base:phaseBase,candidate:phaseCandidate}=await import(join(root,"..","png-import-native-phases-candidate.ts"));
const phase=proof.candidates.find((row:any)=>row.path===phasePath);
assert(phase&&phase.base===phaseBase&&phase.sha256==="da8fe9cc3277f98380f0f6071fb0a6b4c65be1fbe5a9586e04c4ba69a15895b5");
assert.equal(digest(phaseCandidate(await readFile(phasePath,"utf8"))),phase.sha256);
const cap=await Bun.file(capture).json();assert.equal(cap.exit.status,0);assert.equal(proof.receiptSha256,cap.receipt.sha256);
const receiptPath=resolve(cap.receipt.path);assert.equal(resolve(proof.receipt),receiptPath);assert.equal(await hash(receiptPath),cap.receipt.sha256);
const receipt=await Bun.file(receiptPath).json();
const normalized=(value:string)=>value.replaceAll("\\\\","/");
const inputs=receipt.inputs.filter((row:any[])=>row[1]==="file").map((row:any[])=>({path:normalized(receipt.strings[row[0]]),sha256:row[2]}));
for(const item of proof.candidates){const found=inputs.filter((row:any)=>row.path.endsWith("/"+normalized(item.path)));assert.equal(found.length,1,"compiler source count "+item.path);assert.equal(found[0].sha256,item.sha256,"compiler source digest "+item.path);}
const output=receipt.units.flatMap((unit:any)=>unit.artifacts??[]).filter((entry:any)=>basename(receipt.strings[entry.path])===stem+".wasm");
assert.equal(output.length,1);assert.match(output[0].sha256??"",/^[0-9a-f]{64}$/);assert.equal(proof.artifactSha256,output[0].sha256);assert.equal(await hash(retained),output[0].sha256);
`;
source=source.slice(0,start)+verification+source.slice(end);
const browserStart=source.indexOf('  const occupied = Bun.file(');
const browserEnd=source.indexOf('\n} finally {',browserStart);
assert(browserStart>=0&&browserEnd>browserStart,"Preview boundary drift");
const wait=`
  console.log("[PNG IMPORT PHASES] Preview ready; enable diagnostics before guest boot",url);
  const stopped = await Promise.race([
    new Promise<string>(resolve => { process.once("SIGINT",()=>resolve("SIGINT")); process.once("SIGTERM",()=>resolve("SIGTERM")); }),
    preview.exited.then(()=>"preview-exited"),
  ]);
  assert.notEqual(stopped,"preview-exited","Preview exited unexpectedly");
`;
source=source.slice(0,browserStart)+wait+source.slice(browserEnd);
new Bun.Transpiler({loader:"ts"}).transformSync(source);
if(process.argv.includes("--check")) {
  console.log("[PNG IMPORT PHASES] package source and syntax verified; no artifact or preview required");
  process.exit(0);
}
assert(process.argv.includes("--serve"),"Specify --check or --serve");
await plugin({name:"png-import-v4-phase-package",setup(build){build.onLoad({filter:/aligned16-v3-package[.]ts$/},async a=>({contents:source,loader:"ts",resolveDir:dirname(a.path)}));}});
await import(target);
