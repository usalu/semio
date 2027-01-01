/** 🧪 Rehearses the acceptance gate using synthetic evidence and an isolated checkout. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import compilerBinding from "./bim-acceptance-compiler-binding.vectors.json";
import { createHash } from "node:crypto";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { mkdir, mkdtemp, readFile, readdir, rm, stat, symlink, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { installBimPages, recoverBimPagesCheckoutV1, sealBimPagesCandidateV1 } from "./pages-install.ts";
import { bimPagesPromotionPortsV1, promoteReviewedBimPagesV1 } from "./bim-pages-promotion.ts";
import { bimFinalSourceNamesV1 } from "./bim-final-source.ts";
import { readPagesAcceptanceBundleV1 } from "./bim-pages-acceptance-bundle.mjs";
import { writeCandidate } from "./site/compact-candidate.mjs";
import { pagesBrowserProofV1, scenariosV1, optionalScenariosV1, houseExportPhasesV1 } from "./bim-acceptance-runner.mjs";
import { expectedUpgradeCohortPinsV1 } from "./site/upgrade-custody.mjs";
import { bimSpeedModelsV1, bimSpeedFixtureIdsV1, bimSpeedActionsV1, bimSpeedProofV1 } from "./bim-speed-proof.ts";
import { writeGapReportFixtureV1 } from "./bim-gap-report-fixture.mjs";

import { SITE_MANIFEST, sitePromotionReceiptTextV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

const hash = (x: string | Buffer) => createHash("sha256").update(x).digest("hex");
const text = (x: unknown) => JSON.stringify(x, null, 2) + "\n";
const exec = promisify(execFile);
const fixtureCommand = async (args: string[]) => {
  try {
    const output = await exec("repo", args, { encoding: "utf8", timeout: 30000, env: {
      ...process.env, SEMIO_LANGUAGE: "en", GIT_CONFIG_NOSYSTEM: "1",
      GIT_CONFIG_GLOBAL: process.platform === "win32" ? "NUL" : "/dev/null",
    } });
    return { status: 0, ...output };
  } catch (error) {
    const failure = error as Error & { code?: number; stdout?: string; stderr?: string };
    if (typeof failure.code !== "number") throw error;
    return { status: failure.code, stdout: failure.stdout ?? "", stderr: failure.stderr ?? "" };
  }
};
const git = async (root: string, ...args: string[]) => {
  const result = await fixtureCommand(["tools", "exec", "--light", "git", "--", "-C", root, ...args]);
  if (result.status !== 0) throw Error("Disposable Git failed: " + result.stderr);
  return result.stdout.trim();
};
const put = async (root: string, path: string, bytes: string | Buffer) => { const name = join(root, path); await mkdir(dirname(name), { recursive: true }); await writeFile(name, bytes); };
const witnesses = (name: string) => { const kind = name.endsWith("Plan") ? "canvas" : "camera"; const before = kind === "canvas" ? 1 : { position:[1,2,3], target:[0,0,0], zoom:1 }; const after = kind === "canvas" ? 2 : { position:[1,2,4], target:[0,0,0], zoom:1 }; return Array.from({length:name.startsWith("zoom") ? 2 : 1}, () => ({kind,before,after,observationsMs:[16.7]})); };
const row = (n: number, target: number) => ({ count: n, withoutVisibleChange: 0, blankFrames: 0, targetMs: target, p95Ms: target, met: true, observationsMs: Array(n).fill(target) });
const speedReport = (model: string) => ({ model, renderer: "ANGLE (Apple, ANGLE Metal Renderer: Apple M1, Unspecified Version)", fixture: { id: bimSpeedFixtureIdsV1[model], before: 2, after: 3, fingerprint: bimSpeedModelsV1[model].fingerprint }, samples: 8, failures: [], skipped: [], open: { plan: 1, world: 1 }, actions: { ...Object.fromEntries(Object.entries(bimSpeedActionsV1).map(([k,[n,t]]) => [k,row(n,t)])), "openSchedule.schedule": { count: 1, p95Ms: 1, observationsMs: [1], withoutVisibleChange: 0, blankFrames: 0, targetMs: null, met: null } }, frames: Object.fromEntries(["panPlan", "zoomPlan", "zoomWorld", "orbitWorld"].map(k => [k,{...row(witnesses(k).length,16.7),witnesses:witnesses(k)}])) });
const before = ["previous release asset cached", "the drawing changes a stored document", "wall on the first deployment", "the page is the second deployment", "previous asset range is available from the union host", "candidate worker retains both release cohorts", "previous asset remains in the release cache", "cached range did not reach the host", "cached previous asset range survives the update"];
const after = ["drawing goes on", "and is kept over a reload", "no notice after the reload", "no refused request", "no error"];

/** 🔬 Exercises four acceptance verifiers and proves no destination change on each rejection. */
export async function rehearsePagesAcceptanceV1() {
  const generated = join(import.meta.dirname, "🗑️generated"); await mkdir(generated, { recursive: true });
  const work = await mkdtemp(join(generated, "pa-"));
  const candidate = join(generated, "pc-" + work.split(/[\\/]/u).at(-1));
  try {
    const checkout = join(work, "p"), evidence = join(work, "e"); await mkdir(checkout); await mkdir(evidence);
    await git(checkout,"init","-q");
    const oldAsset = "committed.a/asset", currentAsset = "current.b/asset";
    const oldData = Buffer.from("old committed asset payload"); const currentData = Buffer.from("old current asset payload!");
    const releaseOf = (tree: string, data: Buffer) => JSON.stringify({ trees: ["/" + tree + "/"], large: { ["/" + tree + "/asset"]: hash(data).slice(0,16) } });
    const committedRelease = releaseOf("committed.a", oldData), currentRelease = releaseOf("current.b", currentData);
    const committed: Record<string,string|Buffer> = { "CNAME":"bim.semio-tech.com", "README.md":"readme", ".nojekyll":"", "index.html":"committed index", "storage-worker.js":"committed worker", "release.json":committedRelease, [oldAsset]:oldData };
    for (const [path, bytes] of Object.entries(committed)) await put(checkout,path,bytes);
    await git(checkout,"add","-A"); await git(checkout,"-c","user.name=Rehearsal","-c","user.email=rehearsal@example.invalid","commit","-q","-m","disposable fixture");
    const head = await git(checkout,"rev-parse","--verify","HEAD"); assert.match(head,/^[a-f0-9]{40}$/u);
    const current: Record<string,string|Buffer> = { ...committed, "index.html":"current index", "storage-worker.js":"current worker", "release.json":currentRelease, [currentAsset]:currentData };
    const priorReceiptEntries=Object.entries(current).filter(([path])=>!["CNAME","README.md",oldAsset].includes(path))
      .map(([path,value])=>({path,bytes:Buffer.byteLength(value),sha256:hash(value)}));
    current[SITE_MANIFEST]=sitePromotionReceiptTextV1(priorReceiptEntries);
    for (const [path, bytes] of Object.entries(current)) await put(checkout,path,bytes);
    const index = await readFile(join(checkout,".git/index"));
    const files = await Promise.all(Object.entries(current).map(async ([path, value]) => { const bytes=Buffer.from(value); return { path, bytes:bytes.length, sha256:hash(bytes), executable:Boolean((await stat(join(checkout,path))).mode & 0o111) }; }));
    const baseline = { schema:"bim-pages-checkout/v1", root:checkout, head, indexSha256:hash(index), currentTrees:["current.b"], committedTrees:["committed.a"], files };
    const baselinePath=join(work,"baseline.json"), baselineBytes=text(baseline), baselineSha256=hash(baselineBytes); await writeFile(baselinePath,baselineBytes);
    const trees=["/🔌️plugin-modules.aaaaaaaaaaaaaaaa/","/renderer-modules.bbbbbbbbbbbbbbbb/","/🖼️assets.cccccccccccccccc/","/🧶️bundles.dddddddddddddddd/"];
    const module=trees[0]!.slice(1)+"🏬️bim/", componentSha256="4".repeat(64), sourceCut="5".repeat(64), provenanceSha256="6".repeat(64);
    const candidateRelease=JSON.stringify({trees,large:{}}), releaseSha256=hash(candidateRelease);
    const component={schema:"semio.plugin.component-receipt/v1",pluginId:"bim",packageId:"semio:bim",profile:"release",target:"wasm32-wasip2",wasmSha256:componentSha256,wasmBytes:8,semanticDescriptorSha256:"1".repeat(64),toolchain:"rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)",sourceTreeDigest:"2".repeat(64),provenanceSha256:"3".repeat(64)};
    const incoming: [string,string][] = [["index.html","candidate index"],[".nojekyll",""],["storage-worker.js","candidate worker"],["release.json",candidateRelease],...trees.map(tree=>[tree.slice(1)+"leaf.txt","asset"] as [string,string]),[module+"🧾️receipt.json",text(component)],[module+"🧾️transpile.json",JSON.stringify({rawComponentSha256:componentSha256})]];
    await writeCandidate(candidate,incoming.map(([path,value])=>({path,source:Buffer.from(value)})));
    const compilerIdentity = { componentSha256, componentReceiptSha256: hash(text(component)) };
    await assert.rejects(sealBimPagesCandidateV1(candidate,componentSha256,undefined,{...compilerIdentity,componentReceiptSha256:"f".repeat(64)}),/shipped BIM component receipt differs/i);
    const {receiptSha256:candidateSha256}=await sealBimPagesCandidateV1(candidate,componentSha256,undefined,compilerIdentity);
    const finalSource = text({ schema: "synthetic-bim-source-fixture/v1", sourceCut });
    await writeFile(join(work, bimFinalSourceNamesV1[0]), finalSource, { flag: "wx" });
    const guardedBuild = { schema:"semio.bim.quarantined-build/v1", task:"@semio-tech/framework-os-dev:build-bim-react-release",
      candidateReceipt:hash(finalSource), candidateDigest:sourceCut, laneDigest:"sha256:"+"8".repeat(64),
      laneRoot:work, workspace:work, state:work, raw:work, storeReceipt:join(work,"store.json"), storeReceiptSha256:"9".repeat(64),
      compiler:{sourceRoot:work, provenance:join(work,"compiler.json"), provenanceSha256, componentSha256, componentReceiptSha256:hash(text(component))} };
    const buildPath=join(work,"build.json"), buildBytes=text(guardedBuild); await writeFile(buildPath,buildBytes);
    const buildPin={path:buildPath,sha256:hash(buildBytes)};
    await mkdir(join(evidence,"gaps-views"));
    const shot=join(evidence,"gaps-views","01-outliner-open-view.png"), png=Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR4AWP8DwQMQMDEAAUAPfgEADYYS7QAAAAASUVORK5CYII=","base64"); await writeFile(shot,png);
    const suppliedVisuals=[{group:"gaps-views",check:"outliner-open-view",look:"Synthetic fixture",screenshot:shot,sha256:hash(png)}];
    const { reports: gapReports, checks: visualChecks, suiteSha256 }=await writeGapReportFixtureV1(evidence,suppliedVisuals);
    const visualManifest={status:"pending",checks:visualChecks,reports:gapReports}; const manifestText=text(visualManifest); await writeFile(join(evidence,"visual-review.json"),manifestText);
    const scenarios=[...scenariosV1.filter(x=>x.name!=="house"),...houseExportPhasesV1,...optionalScenariosV1].map(x=>x.name);
    const browser=pagesBrowserProofV1({candidateSha256,componentSha256,sourceCut,provenanceSha256,releaseSha256,visualManifestSha256:hash(manifestText), suiteSha256, scenarios});
    const browserText=text(browser), visual={schema:"semio.bim.pages-visual-verdict/v1",candidateSha256,browserProofSha256:hash(browserText),visualManifestSha256:hash(manifestText),reviewer:"synthetic-fixture",checks:visualManifest.checks.map(({look,...x})=>({...x,result:"pass"}))};
    const reports: Record<string,string>={}; for(const model of ["house","office","empty"]) {const data=text(speedReport(model)); reports[model]=hash(data); await writeFile(join(evidence,model+".json"),data);}
    const speed=bimSpeedProofV1({candidateSha256,componentSha256,sourceCut,provenanceSha256,releaseSha256,suiteSha256},reports);
    const cohorts=await expectedUpgradeCohortPinsV1(baseline,checkout);
    const upgrade={schema:"bim-pages-upgrade-proof/v1",candidateSha256,releaseSha256,baselineSha256,suiteSha256,cohorts:cohorts.map((x:any)=>({cohort:x.cohort,oldReleaseSha256:x.oldReleaseSha256,results:["en","de"].map(language=>({language,asset:x.asset,checks:[...before,"the original wall identities and axes survive the update",...after.slice(0,2),"the original wall identities and axes survive reload",...after.slice(2)].map(name=>({name,pass:true}))}))}))};
    const values: Record<string,any> = {browser,visual,speed,upgrade};
    const buildBundle=async () => { const records: Record<string,unknown>={}; for(const [kind,value] of Object.entries(values)){const data=text(value), path=kind+".json"; await writeFile(join(evidence,path),data); records[kind]={path,sha256:hash(data)};} const bytes=text({schema:"semio.bim.pages-acceptance-bundle/v1",records}); const path=join(evidence,"bundle.json"); await writeFile(path,bytes); return {path,sha256:hash(bytes),build:buildPin}; };
    const snapshot=async () => { const result: Record<string,string>={}; const walk=async (dir:string,prefix="")=>{for(const entry of await readdir(dir,{withFileTypes:true})){if(!prefix && entry.name===".git")continue;const rel=prefix?prefix+"/"+entry.name:entry.name; if(entry.isDirectory())await walk(join(dir,entry.name),rel);else result[rel]=hash(await readFile(join(dir,entry.name)));}};await walk(checkout); assert.equal((await readdir(work)).includes("p.publishing"), false); result[".git/index"]=hash(await readFile(join(checkout,".git/index"))); result[".git/HEAD"]=await git(checkout,"rev-parse","--verify","HEAD");return result;};
    const original=await snapshot(), originalValues=structuredClone(values);
    await put(checkout,SITE_MANIFEST,"changed prior receipt");
    await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,false),/Pages file changed at \.semio-site\.json/);
    await put(checkout,SITE_MANIFEST,current[SITE_MANIFEST]!);
    assert.deepEqual(await snapshot(),original);

    const oversizedBundle=await buildBundle(),oversizedBrowser=Buffer.alloc(256*1024+1),oversizedIndex=JSON.parse(await readFile(oversizedBundle.path,"utf8"));
    await writeFile(join(evidence,"browser.json"),oversizedBrowser);oversizedIndex.records.browser.sha256=hash(oversizedBrowser);
    const oversizedIndexBytes=text(oversizedIndex);await writeFile(oversizedBundle.path,oversizedIndexBytes);
    await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,{...oversizedBundle,sha256:hash(oversizedIndexBytes)}),/bounded Pages browser evidence/i);assert.deepEqual(await snapshot(),original);
    await buildBundle();
    const speedHouse=join(evidence,"house.json"),speedCopy=join(evidence,"house-copy.json"),speedBytes=await readFile(speedHouse);
    await writeFile(speedCopy,speedBytes);await rm(speedHouse);await symlink(speedCopy,speedHouse,"file");
    const symlinked=await buildBundle();await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,symlinked),/physical speed report/i);assert.deepEqual(await snapshot(),original);
    await rm(speedHouse);await writeFile(speedHouse,speedBytes);await rm(speedCopy);
    console.log("Prepared disposable Pages checkout and acceptance evidence.");
    const cli=(...args:string[])=>fixtureCommand(["tools","exec","--light","bun","--",join(import.meta.dirname,"pages-install.ts"),candidate,checkout,baselinePath,baselineSha256,candidateSha256,...args]);
    for(const mode of ["--check","--apply"]) { const result=await cli(mode); assert.notEqual(result.status,0,mode+" must require complete acceptance"); assert.match(result.stderr+result.stdout,/acceptance/i); assert.deepEqual(await snapshot(),original); }
    const plan=await cli("--plan"); assert.equal(plan.status,0,plan.stderr+plan.stdout); assert.deepEqual(await snapshot(),original);
    const validCli=await buildBundle(), checked=await cli("--check",validCli.path,validCli.sha256,buildPin.path,buildPin.sha256); assert.equal(checked.status,0,checked.stderr+checked.stdout); assert.deepEqual(await snapshot(),original);
    for(const kind of ["browser","visual","speed","upgrade"]) {
      Object.assign(values,structuredClone(originalValues));
      if(kind==="browser")values.browser.candidateSha256="f".repeat(64);
      if(kind==="visual")values.visual.checks[0].result="fail";
      if(kind==="speed")values.speed.sourceCut="f".repeat(64);
      if(kind==="upgrade")values.upgrade.cohorts[0].results[0].checks[0].pass=false;
      const acceptance=await buildBundle(); const errors: Record<string,RegExp> = { browser:/browser proof identity differs/i, visual:/invalid visual check verdict/i, speed:/speed proof identity differs/i, upgrade:/failed upgrade check/i }; await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,acceptance), errors[kind]); assert.deepEqual(await snapshot(),original,kind+" refusal changed checkout");
    }
    using compilerOracle = new Database(":memory:");
    const validCompiler = compilerOracle.query("SELECT json_extract(?1, '$.sourceCut') = ?2 AND json_extract(?1, '$.provenanceSha256') = ?3 AS valid");
    assert.equal((validCompiler.get(text(originalValues.browser), sourceCut, provenanceSha256) as {valid:number}).valid,1);
    const fields = {candidateDigest:"sourceCut",provenanceSha256:"provenanceSha256"} as const;
    for (const [,changed,accepted] of compilerBinding) {
      if (changed !== "candidateDigest" && changed !== "provenanceSha256") continue;
      const field = fields[changed];
      Object.assign(values,structuredClone(originalValues));
      values.browser[field]=values.speed[field]="f".repeat(64);
      values.visual.browserProofSha256=hash(text(values.browser));
      assert.equal(Boolean((validCompiler.get(text(values.browser), sourceCut, provenanceSha256) as {valid:number}).valid),accepted);
      const rewritten=await buildBundle();
      await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,false,undefined,rewritten),new RegExp("browser proof identity differs: "+field,"i"));
      assert.deepEqual(await snapshot(),original);
    }
    const untouched = await buildBundle();
    await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,false,undefined,{path:untouched.path,sha256:untouched.sha256} as never),/requires the separately pinned guarded build receipt/i);
    const replacedBuild = text({...guardedBuild,compiler:{...guardedBuild.compiler,componentReceiptSha256:"f".repeat(64)}});
    await writeFile(buildPath,replacedBuild);
    await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,false,undefined,untouched),/guarded BIM build receipt changed/i);
    await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,false,undefined,{...untouched,build:{path:buildPath,sha256:hash(replacedBuild)}}),/shipped BIM component receipt differs/i);
    await writeFile(buildPath,buildBytes);
    const reportPath=join(evidence,"gaps-views","acceptance-gaps.json"), reportBytes=await readFile(reportPath), report=JSON.parse(reportBytes.toString("utf8"));
    for (const checks of [report.checks.filter((row:any)=>row.check!=="sheet-displayed-ceiling-plan"), report.checks.filter((row:any)=>!row.check.endsWith("-de")), [...report.checks,report.checks[0]]]) {
      const changedReport=Buffer.from(JSON.stringify({...report,checks})); await writeFile(reportPath,changedReport);
      const changedManifest={...visualManifest,reports:visualManifest.reports.map((row:any)=>row.scenario==="gaps-views"?{...row,sha256:hash(changedReport)}:row)};
      const changedText=text(changedManifest); await writeFile(join(evidence,"visual-review.json"),changedText);
      Object.assign(values,structuredClone(originalValues)); values.browser.visualManifestSha256=hash(changedText);
      values.visual.visualManifestSha256=hash(changedText); values.visual.browserProofSha256=hash(text(values.browser));
      const bad=await buildBundle(); await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,bad),/Gap report coverage/); assert.deepEqual(await snapshot(),original);
    }
    const suppressed = "sheet-displayed-ceiling-plan";
    const downgraded = Buffer.from(JSON.stringify({...report, checks:report.checks.map((row:any)=>row.check===suppressed?{...row,status:"ok",look:null,screenshot:null}:row)}));
    await writeFile(reportPath,downgraded);
    const reduced = text({...visualManifest,checks:visualManifest.checks.filter(row=>row.check!==suppressed),
      reports:visualManifest.reports.map(row=>row.scenario==="gaps-views"?{...row,sha256:hash(downgraded)}:row)});
    await writeFile(join(evidence,"visual-review.json"),reduced);
    Object.assign(values,structuredClone(originalValues));
    values.browser.visualManifestSha256=hash(reduced);
    values.visual={...values.visual,visualManifestSha256:hash(reduced),browserProofSha256:hash(text(values.browser)),checks:values.visual.checks.filter((row:any)=>row.check!==suppressed)};
    const downgradedBundle=await buildBundle();
    await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,downgradedBundle),/required visual review/);
    assert.deepEqual(await snapshot(),original);
    await writeFile(reportPath,reportBytes); await writeFile(join(evidence,"visual-review.json"),manifestText);
    for (const badImage of [png.subarray(0,8),png.subarray(0,30),Buffer.from(png.map((value,index)=>index===png.length-5?value^1:value))]) {
      await writeFile(shot,badImage);
      const changedText=text({...visualManifest,checks:visualManifest.checks.map(row=>row.screenshot==="gaps-views/01-outliner-open-view.png"?{...row,sha256:hash(badImage)}:row)});
      await writeFile(join(evidence,"visual-review.json"),changedText);
      Object.assign(values,structuredClone(originalValues));values.browser.visualManifestSha256=hash(changedText);
      values.visual.visualManifestSha256=hash(changedText);values.visual.browserProofSha256=hash(text(values.browser));
      values.visual.checks=values.visual.checks.map((row:any)=>row.screenshot==="gaps-views/01-outliner-open-view.png"?{...row,sha256:hash(badImage)}:row);
      const rewritten=await buildBundle();
      await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,rewritten),/Invalid PNG screenshot/);
      assert.deepEqual(await snapshot(),original);
    }
    await writeFile(shot,png);await writeFile(join(evidence,"visual-review.json"),manifestText);
    Object.assign(values,structuredClone(originalValues)); const acceptance=await buildBundle();
    await writeFile(shot,Buffer.from("tampered")); await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,acceptance), /Screenshot bytes mismatch/); assert.deepEqual(await snapshot(),original); await writeFile(shot,png);
    const housePath=join(evidence,"house.json"), house=await readFile(housePath); await writeFile(housePath,"{}"); await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,acceptance), /Speed report digest differs/); assert.deepEqual(await snapshot(),original); await writeFile(housePath,house);

    const pending = checkout + ".publishing", partial = "interrupted new index", journal = text({ remove: ["index.html"], add: ["index.html"] });
    await put(pending,".semio-installation","semio-static-site-installation-v1\n");
    await put(pending,"old/index.html",current["index.html"]!);
    await put(pending,"journal.json",journal);
    await put(checkout,"index.html",partial);
    values.browser.candidateSha256="f".repeat(64);
    const invalid=await buildBundle();
    await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,invalid),/interrupted publication/i);
    await assert.rejects(installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,false,undefined,invalid),/interrupted publication/i);
    assert.equal(await readFile(join(checkout,"index.html"),"utf8"),partial);
    assert.equal(await readFile(join(pending,"journal.json"),"utf8"),journal);
    assert.equal(await readFile(join(pending,"old/index.html"),"utf8"),current["index.html"]);
    assert.equal(await recoverBimPagesCheckoutV1(checkout),true);
    assert.deepEqual(await snapshot(),original);
    assert.equal(await recoverBimPagesCheckoutV1(checkout),false);
    Object.assign(values,structuredClone(originalValues));
    const valid=await buildBundle();
    const {records}=await readPagesAcceptanceBundleV1(valid.path,valid.sha256);
    const pointer=(row:{path:string;sha256:string})=>({path:row.path,pin:row.sha256});
    const mountedPath=join(work,"mounted-dxf-fixture.json"),mountedBytes=text({passed:true});
    await writeFile(mountedPath,mountedBytes,{flag:"wx"});
    const mountedDxf={path:mountedPath,pin:hash(mountedBytes)};
    const verifyMountedFixture=async(sourcePin:string,proof:{path:string;pin:string})=>{
      assert.equal(sourcePin,guardedBuild.candidateReceipt);
      assert.deepEqual(proof,mountedDxf);
      assert.deepEqual(await readFile(proof.path),Buffer.from(mountedBytes));
    };
    const pendingReview=text({schema:"semio.bim.pages-pending-review/v1",candidate,candidatePin:candidateSha256,
      build:pointer(valid.build),sourcePin:guardedBuild.candidateReceipt,mountedDxf,baseline:baselinePath,baselinePin:baselineSha256,checkout,
      browser:pointer(records.browser),speed:pointer(records.speed),upgrade:pointer(records.upgrade)});
    const reviewPath=join(work,"pending-review.json");
    await writeFile(reviewPath,pendingReview,{flag:"wx"});
    const promotion={root:generated,checkout,baseline:baselinePath,baselinePin:baselineSha256,
      review:{path:reviewPath,pin:hash(pendingReview)},visual:pointer(records.visual),signal:new AbortController().signal};
    const ports=bimPagesPromotionPortsV1({root:work,signal:promotion.signal},verifyMountedFixture);
    const promotionCheck=await promoteReviewedBimPagesV1({...promotion,apply:false},ports);
    try {assert.deepEqual(await snapshot(),original);} finally {await rm(promotionCheck.bundle.path);}
    const promotionApply=await promoteReviewedBimPagesV1({...promotion,apply:true},ports);
    await rm(promotionApply.bundle.path);
    for(const [path,value] of incoming) assert.deepEqual(await readFile(join(checkout,path)),Buffer.from(value),path);
    for(const path of ["CNAME","README.md",oldAsset,currentAsset]) assert.deepEqual(await readFile(join(checkout,path)),Buffer.from(current[path]!));
    assert.equal(hash(await readFile(join(checkout,SITE_MANIFEST))),candidateSha256);
    assert.equal(hash(await readFile(join(checkout,".git/index"))),hash(index)); assert.equal(await git(checkout,"rev-parse","--verify","HEAD"),head);
    assert.equal((await readdir(work)).includes("p.publishing"),false);
    console.log("PASS: tampered evidence and an interrupted publication refused without mutation; explicit recovery and synthetic install verified");
  } finally { await Promise.all([work,candidate].map(path=>rm(path,{recursive:true,force:true}))); }
}
if(import.meta.main) await rehearsePagesAcceptanceV1();
