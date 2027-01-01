/** 📦 Publishes the signed texture release only after its complete exact regression suite. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {basename,dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {r370BrowserFiles,r370BrowserFingerprint,r370BrowserSlices} from "./ifc-r370-browser-sweep.ts";

const root=import.meta.dirname,generated=resolve(root,"🗑️generated"),checkout="/Users/ueli/Documents/ifc.semio-tech.com";
const pin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a";
const prior="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8";
const normal=resolve(generated,"r370-a"),auth=resolve(generated,"r370-auth");
const recipe="ifc-standalone-r370-portable.ts",planName="ifc-standalone-r370-plan.json",planFile=resolve(generated,planName);
const installer=resolve(root,"ifc-earlier-property-install.ts");
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

async function invoke(args:string[],env=process.env){
 const child=Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{stdin:"inherit",stdout:"inherit",stderr:"inherit",env});
 assert.equal(await child.exited,0,args[0]);
}

async function output(directory:string){
 try{return await readFile(resolve(directory,"output.log"),"utf8");}
 catch(error){
  if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;
  return Buffer.from(Bun.gunzipSync(await readFile(resolve(directory,"output.log.gz")))).toString("utf8");
 }
}

const [run,registry,mode]=Bun.argv.slice(2);
assert.equal((await inspectStandaloneIfcPages(normal)).sha256,pin);
await readPinnedStandaloneIfcSite(auth,pin);
await readPinnedStandaloneIfcSite(checkout,prior);
await invoke([resolve(root,recipe),"--plan"]);
const planBytes=await readFile(planFile),planPin=digest(planBytes);
const plan=JSON.parse(planBytes.toString("utf8"));
assert.equal(plan.version,1);assert.equal(plan.scope,"ifc-standalone-signed-texture-repeat");assert.equal(plan.files.length,1);
const [entry]=plan.files;
const target=resolve(dirname(appPath),"texture.ts");
assert.equal(entry.file,relative(process.cwd(),target));
assert.notEqual(entry.before,entry.after);
assert.match(entry.after,/^[a-f0-9]{64}$/u);
assert.equal(digest(await readFile(target)),entry.before);
await invoke([installer,planName,planPin,recipe]);
if(run==="--preflight"){
 assert.equal(registry,undefined);
 console.log(JSON.stringify({preflight:true,pin,plan:planPin,prior}));
} else {
 const verifyOnly=mode==="--verify-nested";
 const nested=verifyOnly||mode==="--recover-nested";
 assert.ok(nested||mode==="--apply");
 if(nested){
  assert.equal(run,"20261231T192708797Z-57770-70bjmd");
  assert.equal(digest(await readFile(resolve(root,"ifc-r370-after-r369.ts"))),"4c6abf8c2fcf49d94571df42a0b6270c05e7f990b74fa5205dbbc45127350602");
 }
 assert.match(run??"",/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
 assert.match(registry??"",/^[a-f0-9]{64}$/u);
 assert.equal(await r370BrowserFingerprint(),registry);
 const directory=resolve(".cache/f/runs",run!);
 const deadline=performance.now()+10_800_000;
 for(;;){
  const progress=await Bun.file(resolve(directory,"run.json")).json();
  assert.equal(progress.id,run);
  if(progress.state!=="running"){
   assert.equal(progress.state,nested?"failed":"finished");
   if(nested)assert.match(JSON.stringify(progress.command),/ifc-r370-after-r369[.]ts/u);
   assert.equal(progress.exitCode,nested?1:0);break;
  }
  assert.ok(performance.now()<deadline,"Qualified R370 sweep has not completed");
  await Bun.sleep(15_000);
 }
 const log=await output(directory);
 if(nested)assert.match(log,/^AssertionError: No managed R370 qualification receipt$/mu);
 const final=log.split("\n").findLast(line=>line.startsWith('{"candidate":'));
 assert.ok(final);
 assert.deepEqual(JSON.parse(final),{candidate:normal,manifestSha256:pin,caseManifest:registry,outcomes:Array(r370BrowserSlices.length).fill(0)});
 const slices=log.split(/(?=^bun test v)/mu).filter(text=>text.startsWith("bun test v"));
 assert.equal(slices.length,r370BrowserSlices.length);
 const qualified={files:0,cases:0,assertions:0};
 for(const [index,result] of slices.entries()){
  const slice=index+"/"+slices.length,files=r370BrowserSlices[index]!;
  const row=result.split("\n").find(line=>line.startsWith('{"slice":"'+slice+'"'));
  assert.ok(row,slice);
  assert.deepEqual(JSON.parse(row),{slice,candidate:index===15||index===16?auth:normal,manifestSha256:pin,caseManifest:registry,cases:files.map(file=>basename(file)),exit:0});
  const evidence=parseFileEvidence(result,files.map(file=>relative(process.cwd(),file)+":"));
  assert.equal(evidence.fail,0);
  qualified.files+=files.length;qualified.cases+=evidence.pass;qualified.assertions+=evidence.assertions;
 }
 assert.equal(qualified.files,r370BrowserFiles.length);
 assert.equal(await r370BrowserFingerprint(),registry);
 assert.equal(digest(await readFile(planFile)),planPin);
 await readPinnedStandaloneIfcSite(checkout,prior);
 await readPinnedStandaloneIfcSite(auth,pin);
 if(verifyOnly){
  console.log(JSON.stringify({verified:true,pin,registry,qualified,planPin,prior}));
  process.exit(0);
 }
 await invoke([installer,planName,planPin,recipe,"--apply"]);
 assert.equal(digest(await readFile(target)),entry.after);
 const ordinary=resolve(generated,"r370-ordinary");
 await invoke([resolve(dirname(appPath),"build.ts"),ordinary]);
 assert.equal((await inspectStandaloneIfcPages(ordinary)).sha256,pin);
 await invoke([resolve(root,"ifc-poc-stage.ts"),ordinary,checkout,prior,pin]);
 await invoke(["test",resolve(root,"ifc-texture-signed-browser.test.ts")],{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:pin});
 assert.equal((await readPinnedStandaloneIfcSite(checkout,pin)).size,10);
 console.log(JSON.stringify({physical:checkout,pin,registry,qualified}));
}
