/** 🔐 Hold the authenticated release cut for the ordinary public cache qualification. */
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {dirname,basename,join} from "node:path";
import {pathToFileURL} from "node:url";

const [checkout, candidate, retained, sealFile, repo, fixture, artifacts] = process.argv.slice(2);
const seal = JSON.parse(await readFile(sealFile));
const cut = seal.cut;
const {holdCheckoutSnapshotV1} = await import(pathToFileURL(join(checkout,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
const hash = bytes => createHash("sha256").update(bytes).digest("hex");
await holdCheckoutSnapshotV1(checkout,basename(cut));
const manifest = await readFile(join(cut,".snapshot.rows"));
const release = JSON.parse(await readFile(join(dirname(candidate),"release-source.json")));
const receipt = JSON.parse(await readFile(join(cut,".snapshot.json")));
const controls = JSON.parse(await readFile(join(dirname(retained),"release-source.json")));
if (receipt.origin!==checkout || release.source!==receipt.digest || seal.receipt.digest!==receipt.digest ||
    hash(manifest)!==receipt.digest || basename(cut)!==receipt.digest.slice(0,12)) throw Error("Qualified source identity required");
const names = (await readFile(new URL("cache-input-selection-materials.txt",import.meta.url),"utf8")).trimEnd().split("\n");
for (const name of names) {
 if (typeof seal.materials[name]!=="string" || hash(await readFile(join(cut,name)))!==seal.materials[name]) throw Error("Sealed selector material changed: "+name);
}
const subject=async(path,receipt)=>{
 const bytes=await readFile(path),sha256=hash(bytes);
 if(receipt.version!==1||receipt.binary?.name!==basename(path)||receipt.binary.sha256!==sha256||receipt.binary.bytes!==bytes.length){
  throw Error("Registered executable digest mismatch");
 }
 return sha256;
};
const candidateSha256=await subject(candidate,release),retainedSha256=await subject(retained,controls);
console.log(JSON.stringify({source:receipt.digest,candidateSha256,retainedSha256,verifiedSelectorMaterials:names.length,holder:process.pid}));
const env = {...process.env,
  SEMIO_TEST_ARTIFACT_DIR:artifacts, SEMIO_PROOF_NATIVE_CACHE_SELECTION:"1", SEMIO_PROOF_CAPTURED_RUN:"1",
  SEMIO_PROOF_NATIVE_REPO:candidate, SEMIO_PROOF_RETAINED_REPO:retained, SEMIO_PROOF_DEPENDENCY_REPO:candidate,
  SEMIO_QUALIFICATION_SOURCE_CUT:cut, SEMIO_NATIVE_STORAGE_BACKEND:"directory-partition",
  SEMIO_PRIVATE_REPOSITORY_PARENT:"/Volumes/semio-exec-proof/n", SEMIO_TEST_SANDBOX:"/Volumes/semio-exec-proof",
  SEMIO_PROOF_PHYSICAL_DEPENDENCIES:process.env.SEMIO_PROOF_PHYSICAL_DEPENDENCIES};
const portal = [repo,"--repo",checkout,"--lang=en"];
const child = Bun.spawn([...portal,"capacity","run","--memory=768","--jobs=1","--",...portal,"tools","exec","--light","bun","--","test",fixture,
 "-t","ordinary Semio run reuses a retained cache key through native file selection"],{cwd:checkout,env,stdout:"inherit",stderr:"inherit"});
const terminate = signal => child.kill(signal);
for (const signal of ["SIGINT","SIGTERM"]) process.on(signal,()=>terminate(signal));
process.exitCode = await child.exited;
