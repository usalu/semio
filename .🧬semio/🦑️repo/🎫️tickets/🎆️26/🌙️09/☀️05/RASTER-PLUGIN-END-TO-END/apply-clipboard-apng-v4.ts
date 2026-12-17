import assert from "node:assert/strict";
import {existsSync, readFileSync, renameSync, statSync, writeFileSync} from "node:fs";
import {basename,join,resolve} from "node:path";
import {buildPasteAnimatedPublication} from "./clipboard-animated-publication-candidate.ts";
import {validateV4Evidence} from "./clipboard-apng-v4-evidence.ts";
const generated=join(import.meta.dir,"🗑️generated"), stem="clipboard-apng-v4-release";
const hash=(bytes:Uint8Array|string)=>new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const fileHash=(path:string)=>hash(readFileSync(path));
const norm=(s:string)=>s.replaceAll("\\","/");
const inputs=(r:any)=>r.inputs.filter((x:any[])=>x[1]==="file").map((x:any[])=>({path:norm(r.strings[x[0]]),sha256:x[2]}));
const checkInputs=(receipt:any,rows:any[])=>{const files=inputs(receipt);for(const row of rows){const a=files.filter((f:any)=>f.path.endsWith("/"+norm(row.path)));assert.equal(a.length,1,"input count "+row.path);assert.equal(a[0].sha256,row.sha256,"input SHA "+row.path);}};
const run=async(id:string,command:string,markers:string[])=>{assert(/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(id),"run identity");const dir=join(".cache/f/runs",id),record=await Bun.file(join(dir,"run.json")).json();assert.equal(record.id,id);assert.equal(record.exitCode,0,"run failed "+id);assert(record.command.includes(command),"run command mismatch "+id);const log=await Bun.file(join(dir,"output.log")).text();for(const marker of markers)assert(log.includes(marker),"missing witness "+marker);return log;};
const arg=(name:string)=>process.argv.find(x=>x.startsWith(name+"="))?.slice(name.length+1);
const proof=await Bun.file(join(generated,stem+"-proof.json")).json();
assert.equal(proof.candidate,"clipboard-apng-v4");assert.equal(proof.port,6196);
assert.equal(resolve(proof.capture),resolve(join(generated,stem+"-capture.json")));
assert.equal(resolve(proof.artifact),resolve(join(generated,stem+".wasm")));
assert.equal(resolve(proof.cqCapture),resolve(join(generated,"cq-verified-capture.json")));
const changes=await buildPasteAnimatedPublication();assert.equal(changes.size,5);
const rows=[...changes].map(([path,source])=>({path,source,sha256:hash(source),base:fileHash(path)}));
assert.equal(proof.candidates.length,10);
for(const row of rows){const v=proof.candidates.filter((x:any)=>x.path===row.path);assert.equal(v.length,1);assert.equal(v[0].base,row.base);assert.equal(v[0].sha256,row.sha256);}
const notice=rows.find(x=>x.path.includes("paint-stroke"));assert(notice);
assert.equal(notice.sha256,"904b6a0f715ff6a8bac3f37788058f41009d315adc25bd66a1e23b8526748f5a");
assert(notice.source.includes("Animated PNG files are not supported.")&&notice.source.includes("Animierte PNG-Dateien werden nicht unterstützt."));
const cap=await Bun.file(proof.capture).json();assert.equal(cap.exit.status,0);assert.equal(cap.receipt.sha256,proof.receiptSha256);assert.equal(resolve(cap.receipt.path),resolve(proof.receipt));assert.equal(fileHash(proof.receipt),proof.receiptSha256);
const receipt=await Bun.file(proof.receipt).json();checkInputs(receipt,proof.candidates);
for(const row of proof.candidates)assert.equal(fileHash(row.path),row.base,"live baseline "+row.path);
const outputs=receipt.units.flatMap((u:any)=>u.artifacts??[]).filter((x:any)=>basename(receipt.strings[x.path])==="semio_hub_raster_component.wasm");assert.equal(outputs.length,1);assert.equal(outputs[0].sha256,proof.artifactSha256);assert.equal(fileHash(proof.artifact),proof.artifactSha256);
const cq=await Bun.file(proof.cqCapture).json();assert.equal(cq.exit.status,0);assert(cq.command.includes("check")&&cq.command.includes("semio-s-artifact-raster-raster-editor"));assert.equal(cq.receipt.sha256,proof.cqReceiptSha256);assert.equal(fileHash(resolve(cq.receipt.path)),proof.cqReceiptSha256);
await run(proof.cqOuterRun,"repo stage cargo",[]);await run(proof.cqInnerRun,"cargo",[]);
const manifest=await Bun.file(join(generated,"cq","stage.json")).json();const overlay="/Users/ueli/.lv/o/3f08/st-agent-50c46e";assert(cq.command.some((x:string)=>x.startsWith(overlay+"/")));
for(const row of rows){assert.equal(manifest.bases[row.path],row.base);assert.equal(fileHash(join(generated,"cq","tree",row.path)),row.sha256);assert.equal(fileHash(join(overlay,row.path)),row.sha256);}
const pngCapture=await Bun.file(join(generated,"apng-png-test-capture.json")).json();assert.equal(pngCapture.exit.status,0);assert(pngCapture.command.includes("png_decoding::tests::png_animation_policy_preserves_generic_and_rejects_raster_after_crc"));assert.equal(pngCapture.receipt.sha256,"215a29725d311aff06f77d0e389ac0c6ffcbcce42981dfaa8e9ec377c7c05fd4");assert.equal(fileHash(resolve(pngCapture.receipt.path)),pngCapture.receipt.sha256);
const nativeReceipt=await Bun.file(resolve(pngCapture.receipt.path)).json();checkInputs(nativeReceipt,[{path:"🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🦀️.rs",sha256:"b74bc4137fef2c21d11e681b28437ce1671282ec9ff9262555ad1d839487c2bf"},{path:"🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🧪️tests/🦀️.rs",sha256:"b7e7efa2e1754f8279bf5fb660c7541da3d5b073c8e171940ddf738ed8c3fd01"}]);
await run("20261213T184857202Z-31469-b4xuzv","repo stage cargo",["png_animation_policy_preserves_generic_and_rejects_raster_after_crc ... ok","1 passed"]);
const packagePath=join(import.meta.dir,"clipboard-apng-v4-package.ts");assert.equal(fileHash(packagePath),"625283417edc751281cfb4c24249d394e515dea31c3a20b36fee83328207ff46");
const browserRun=arg("--browser");assert(browserRun);const browser=await run(browserRun,"clipboard-apng-v4-package.ts",["[CLIPBOARD APNG V4] four actual scenarios completed","6196","[CLIPBOARD APNG] localized refusal, actor recovery, valid Paste and exact Undo/Redo passed en","[CLIPBOARD APNG] localized refusal, actor recovery, valid Paste and exact Undo/Redo passed de"]);
assert.equal(browser.split("[APNG IMPORT] explicit refusal, unchanged pixels and history passed").length-1,2);
const web=await Bun.file(join(generated,stem+"-web-proof.json")).json();assert.equal(web.candidate,proof.candidate);assert.equal(web.port,6196);assert.equal(web.receiptSha256,proof.receiptSha256);assert.equal(web.artifactSha256,proof.artifactSha256);assert(Array.isArray(web.assets)&&web.assets.length===4);for(const asset of web.assets){assert.equal(basename(asset.name),asset.name);assert.equal(fileHash(join(generated,stem+"-web",asset.name)),asset.sha256);}
validateV4Evidence({...proof,browserRun,nativeCheckPassed:true,browserPassed:true,cqInputsVerified:true,compilerInputsVerified:true,rawArtifactVerified:true,browserImportEn:true,browserImportDe:true,browserPasteEn:true,browserPasteDe:true,browserColorsLayersAndHistory:true,webAssetsVerified:true});
console.log("Verified V4 evidence and five exact original bases");
if(!process.argv.includes("--apply"))process.exit(0);
const stamp=Date.now()+"-"+process.pid,journal=join(generated,"clipboard-apng-v4-live-"+stamp+".json");
const recovery=JSON.stringify({receipt:proof.receiptSha256,artifact:proof.artifactSha256,browserRun,rows:rows.map(row=>({...row,before:readFileSync(row.path,"utf8")}))})+"\n";
writeFileSync(journal,recovery,{flag:"wx"});assert.equal(readFileSync(journal,"utf8"),recovery);
const staged=rows.map((row,index)=>{const temporary=join(generated,"v4-"+stamp+"-"+index);writeFileSync(temporary,row.source,{flag:"wx",mode:statSync(row.path).mode&0o777});assert.equal(fileHash(temporary),row.sha256);return {...row,temporary};});
for(const row of staged){assert.equal(fileHash(row.path),row.base,"source changed before promotion "+row.path);renameSync(row.temporary,row.path);assert.equal(fileHash(row.path),row.sha256);}
console.log("Promoted five CQ sources with recovery journal",journal);
