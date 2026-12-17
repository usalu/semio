import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {plugin} from "bun";
const root=import.meta.dir,target=join(root,"aligned16-v3-package.ts");
let source=await readFile(target,"utf8");
const sha=(text:string)=>new Bun.CryptoHasher("sha256").update(text).digest("hex");
assert.equal(sha(source),"9851cc084684505b13092ea5380eea8b384fdbeb52aa814612e1a11ef84feffa","V3 package source changed");
const once=(text:string,a:string,b:string)=>{assert.equal(text.split(a).length,2,"package anchor changed: "+a);return text.replace(a,b)};
source=once(source,'const generation = "aligned16-v3-release";','const generation = "clipboard-apng-v4-release";');
source=once(source,'const port = 6195;','const port = 6196;');
source=source.replaceAll("[ALIGNED16 V3]","[CLIPBOARD APNG V4]");
const start=source.indexOf('const proof = await Bun.file(');
const end=source.indexOf('\nawait run(["capacity", "run", "--memory=1152"',start);
assert(start>=0&&end>start,"V3 proof boundary changed");
const verification=`
const proof = await Bun.file(join(root, generation + "-proof.json")).json();
assert.equal(proof.candidate,"clipboard-apng-v4");assert.equal(proof.port,port);
assert.equal(resolve(proof.artifact),retained);assert.equal(resolve(proof.capture),capture);
assert(Array.isArray(proof.candidates)&&proof.candidates.length===10);
assert.equal(new Set(proof.candidates.map((row:any)=>row.path)).size,10);
const previous=await Bun.file(join(root,"aligned16-v3-release-proof.json")).json();
assert.equal(previous.candidate,"aligned16-v3");assert.equal(previous.candidates.length,5);
assert.equal(proof.v3Receipt,previous.receiptSha256);assert.equal(proof.v3Artifact,previous.artifactSha256);
assert.equal(await hash(previous.receipt),previous.receiptSha256);assert.equal(await hash(previous.artifact),previous.artifactSha256);
const {buildPasteAnimatedPublication}=await import(join(root,"..","clipboard-animated-publication-candidate.ts"));
const c2=await buildPasteAnimatedPublication();assert.equal(c2.size,5);
const expected=new Map<string,string>([...previous.candidates.map((row:any)=>[row.path,row.sha256] as [string,string]),...[...c2].map(([path,value]:[string,string])=>[path,digest(value)] as [string,string])]);
assert.equal(expected.size,10,"V3 and C2 candidate paths overlap");
const cap=await Bun.file(capture).json();assert.equal(cap.exit.status,0);assert.equal(proof.receiptSha256,cap.receipt.sha256);
const receiptPath=resolve(cap.receipt.path);assert.equal(resolve(proof.receipt),receiptPath);assert.equal(await hash(receiptPath),cap.receipt.sha256);
const receipt=await Bun.file(receiptPath).json();
const normalized=(value:string)=>value.replaceAll("\\\\","/");
const inputs=receipt.inputs.filter((row:any[])=>row[1]==="file").map((row:any[])=>({path:normalized(receipt.strings[row[0]]),sha256:row[2]}));
for(const item of proof.candidates){assert.equal(item.sha256,expected.get(item.path),"candidate mismatch "+item.path);assert.equal(await hash(item.path),item.base,"live baseline changed "+item.path);const found=inputs.filter((row:any)=>row.path.endsWith("/"+normalized(item.path)));assert.equal(found.length,1,"compiler source count "+item.path);assert.equal(found[0].sha256,item.sha256,"compiler source digest "+item.path);}
assert.equal(resolve(proof.cqCapture),resolve(join(root,"cq-verified-capture.json")),"C2 capture identity");
for(const id of [proof.cqOuterRun,proof.cqInnerRun]){assert(typeof id==="string"&&/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/.test(id),"invalid CQ run identity");const state=await Bun.file(join(".cache/f/runs",id,"run.json")).json();assert.equal(state.exitCode,0,"required C2 native test failed or is incomplete: "+id);}
const {assertActualStrictDecoderEvidence}=await import(join(root,"..","strict-decoder-evidence.ts"));const decoderEvidence=await assertActualStrictDecoderEvidence();console.log("[CLIPBOARD APNG V4] independent strict decoder evidence",decoderEvidence);
const cq=await Bun.file(resolve(proof.cqCapture)).json();assert.equal(cq.exit.status,0);assert(cq.command.includes("check")&&cq.command.includes("semio-s-artifact-raster-raster-editor"),"wrong CQ consumer check");assert.equal(cq.receipt.sha256,proof.cqReceiptSha256);assert.equal(await hash(resolve(cq.receipt.path)),proof.cqReceiptSha256,"C2 receipt digest");
const output=receipt.units.flatMap((unit:any)=>unit.artifacts??[]).filter((entry:any)=>basename(receipt.strings[entry.path])===stem+".wasm");
assert.equal(output.length,1);assert.match(output[0].sha256??"",/^[0-9a-f]{64}$/);assert.equal(proof.artifactSha256,output[0].sha256);assert.equal(await hash(retained),output[0].sha256,"retained managed component");
`;
source=source.slice(0,start)+verification+source.slice(end);
const browserStart=source.indexOf('  const gesture = join(root, "..", "raster-react-tool-gestures.ts");');
const browserEnd=source.indexOf('\n} finally {',browserStart);
assert(browserStart>=0&&browserEnd>browserStart,"V3 browser boundary changed");
const browser=`
  const scenarios=[
    {file:"apng-import-refusal-browser.ts",language:"en",marker:"[APNG IMPORT] explicit refusal, unchanged pixels and history passed"},
    {file:"apng-import-refusal-browser.ts",language:"de",marker:"[APNG IMPORT] explicit refusal, unchanged pixels and history passed"},
    {file:"clipboard-apng-refusal-browser.ts",language:"en",marker:"[CLIPBOARD APNG] localized refusal, actor recovery, valid Paste and exact Undo/Redo passed en"},
    {file:"clipboard-apng-refusal-browser.ts",language:"de",marker:"[CLIPBOARD APNG] localized refusal, actor recovery, valid Paste and exact Undo/Redo passed de"},
  ];
  for(const scenario of scenarios){
    const command=["capacity","run","--memory=1280","--","repo","tools","exec","--light","bun","--",join(root,"..",scenario.file),url];
    const child=Bun.spawn(["repo",...command],{env:{...environment,RASTER_APNG_NOTICE_LANGUAGE:scenario.language},stdin:"ignore",stdout:"pipe",stderr:"inherit"});
    let observed="";const decoder=new TextDecoder();for await(const chunk of child.stdout){const text=decoder.decode(chunk,{stream:true});observed+=text;process.stdout.write(text)}observed+=decoder.decode();
    const exit=await child.exited;console.log("[CLIPBOARD APNG V4] scenario",{file:scenario.file,language:scenario.language,exit});
    assert.equal(exit,0,"headful APNG scenario failed");assert(observed.includes(scenario.marker),"exact APNG success marker absent");
  }
  console.log("[CLIPBOARD APNG V4] four actual scenarios completed",url);
`;
source=source.slice(0,browserStart)+browser+source.slice(browserEnd);
if(process.argv.includes("--reuse-web")) {
  const setupStart=source.indexOf('\nawait run(["capacity", "run", "--memory=1152"');
  const setupEnd=source.indexOf('\nconst preview = Bun.spawn(',setupStart);
  assert(setupStart>=0&&setupEnd>setupStart,"V4 package setup boundary changed");
  const reuse=`
const webProof=await Bun.file(join(root,generation+"-web-proof.json")).json();
assert.equal(webProof.candidate,proof.candidate);assert.equal(webProof.port,port);
assert.equal(webProof.receiptSha256,proof.receiptSha256);assert.equal(webProof.artifactSha256,proof.artifactSha256);
const expectedAssets=[".js",".core.wasm",".core2.wasm",".core3.wasm"].map(suffix=>stem+suffix);
assert.deepEqual(webProof.assets.map((asset:any)=>asset.name),expectedAssets);
for(const asset of webProof.assets){const path=join(web,asset.name);assert.equal(Bun.file(path).size,asset.bytes,"held asset size "+asset.name);assert.equal(await hash(path),asset.sha256,"held asset digest "+asset.name);}
if(process.argv.includes("--verify-web")){console.log("[CLIPBOARD APNG V4] existing web proof and held assets verified");process.exit(0);}
`;
  source=source.slice(0,setupStart)+reuse+source.slice(setupEnd);
  const proofWrite=source.indexOf('  await writeFile(join(root, generation + "-web-proof.json")');
  const proofEnd=source.indexOf("\n  console.log(",proofWrite);
  assert(proofWrite>=0&&proofEnd>proofWrite,"V4 web proof write boundary changed");
  source=source.slice(0,proofWrite)+`  assert.deepEqual(assets,webProof.assets,"served assets differ from retained web proof");`+source.slice(proofEnd);
}
const hashes:Record<string,string>={"apng-import-refusal-browser.ts":"93aa684e1a992e4f38d2151965d5af689764c6d32290170adad5c53abee2196e","clipboard-apng-refusal-browser.ts":"b00c909e294144275d760157ab5234212a62a583796fface010e5d63bc0bd84b"};
for(const [file,expected] of Object.entries(hashes)){const test=await readFile(join(root,file),"utf8");assert.equal(sha(test),expected,"scenario changed: "+file);new Bun.Transpiler({loader:"ts"}).transformSync(test);}
new Bun.Transpiler({loader:"ts"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[CLIPBOARD APNG V4] source, four sequential commands and syntax verified; no artifact or browser required");process.exit(0);}
await plugin({name:"clipboard-apng-v4-package",setup(build){build.onLoad({filter:/aligned16-v3-package[.]ts$/},async a=>({contents:source,loader:"ts",resolveDir:dirname(a.path)}));}});
await import(target);
