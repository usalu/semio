/** 🧪 Rehearses the acceptance gate using synthetic evidence and an isolated checkout. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import compilerBinding from "./bim-acceptance-compiler-binding.vectors.json";
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, readdir, rm, stat, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { installBimPages, recoverBimPagesCheckoutV1, sealBimPagesCandidateV1 } from "./pages-install.ts";
import { writeCandidate } from "./site/compact-candidate.mjs";
import { pagesBrowserProofV1, scenariosV1, optionalScenariosV1, houseExportPhasesV1 } from "./bim-acceptance-runner.mjs";
import { expectedUpgradeCohortPinsV1 } from "./site/upgrade-custody.mjs";
import { bimSpeedProofV1 } from "./bim-speed-proof.ts";
import { writeGapReportFixtureV1 } from "./bim-gap-report-fixture.mjs";

const hash = (x: string | Buffer) => createHash("sha256").update(x).digest("hex");
const text = (x: unknown) => JSON.stringify(x, null, 2) + "\n";
const git = (root: string, ...args: string[]) => {
  const result = spawnSync("repo", ["tools", "exec", "--light", "git", "--", "-C", root, ...args], { encoding: "utf8", env: { ...process.env, SEMIO_LANGUAGE: "en", GIT_CONFIG_NOSYSTEM: "1", GIT_CONFIG_GLOBAL: process.platform === "win32" ? "NUL" : "/dev/null" } });
  if (result.status !== 0) throw Error("Disposable Git failed: " + result.stderr);
  return result.stdout.trim();
};
const put = async (root: string, path: string, bytes: string | Buffer) => { const name = join(root, path); await mkdir(dirname(name), { recursive: true }); await writeFile(name, bytes); };
const cases: Record<string, [number, number]> = { "hover.plan": [24,16], "hover.world": [24,16], "wallPreview.plan": [8,16], "drag.plan": [8,16], "commitWall.plan": [10,100], "commitWall.world": [10,100], "commitDrag.plan": [1,100], "commitDrag.world": [1,100], "changeProperty.plan": [8,100], "changeProperty.world": [8,100], "undo.plan": [4,100], "undo.world": [4,100], "switchStorey.plan": [8,100], "switchStorey.world": [8,100], "switchStorey.section": [8,100] };
const row = (n: number, target: number) => ({ count: n, withoutVisibleChange: 0, blankFrames: 0, targetMs: target, p95Ms: target, met: true, observationsMs: Array(n).fill(target) });
const speedReport = (model: string) => ({ model, samples: 8, failures: [], skipped: [], open: { plan: 1, world: 1 }, actions: { ...Object.fromEntries(Object.entries(cases).map(([k,[n,t]]) => [k,row(n,t)])), "openSchedule.schedule": { count: 1, p95Ms: 1 } }, frames: Object.fromEntries(["panPlan", "zoomPlan", "zoomWorld", "orbitWorld"].map(k => [k,row(3,16.7)])) });
const before = ["previous release asset cached", "the drawing changes a stored document", "wall on the first deployment", "the page is the second deployment", "previous asset range is available from the union host", "candidate worker retains both release cohorts", "previous asset remains in the release cache", "cached range did not reach the host", "cached previous asset range survives the update"];
const after = ["drawing goes on", "and is kept over a reload", "no notice after the reload", "no refused request", "no error"];

/** 🔬 Exercises four acceptance verifiers and proves no destination change on each rejection. */
export async function rehearsePagesAcceptanceV1() {
  const generated = join(import.meta.dirname, "🗑️generated"); await mkdir(generated, { recursive: true });
  const work = await mkdtemp(join(generated, "pa-"));
  const candidate = join(generated, "pc-" + work.split(/[\\/]/u).at(-1));
  try {
    const checkout = join(work, "p"), evidence = join(work, "e"); await mkdir(checkout); await mkdir(evidence);
    git(checkout,"init","-q");
    const oldAsset = "committed.a/asset", currentAsset = "current.b/asset";
    const oldData = Buffer.from("old committed asset payload"); const currentData = Buffer.from("old current asset payload!");
    const releaseOf = (tree: string, data: Buffer) => JSON.stringify({ trees: ["/" + tree + "/"], large: { ["/" + tree + "/asset"]: hash(data).slice(0,16) } });
    const committedRelease = releaseOf("committed.a", oldData), currentRelease = releaseOf("current.b", currentData);
    const committed: Record<string,string|Buffer> = { "CNAME":"bim.semio-tech.com", "README.md":"readme", ".nojekyll":"", "index.html":"committed index", "storage-worker.js":"committed worker", "release.json":committedRelease, [oldAsset]:oldData };
    for (const [path, bytes] of Object.entries(committed)) await put(checkout,path,bytes);
    git(checkout,"add","-A"); git(checkout,"-c","user.name=Rehearsal","-c","user.email=rehearsal@example.invalid","commit","-q","-m","disposable fixture");
    const head = git(checkout,"rev-parse","--verify","HEAD"); assert.match(head,/^[a-f0-9]{40}$/u);
    const current: Record<string,string|Buffer> = { ...committed, "index.html":"current index", "storage-worker.js":"current worker", "release.json":currentRelease, [currentAsset]:currentData };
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
    const guardedBuild = { schema:"semio.bim.quarantined-build/v1", task:"@semio-tech/framework-os-dev:build-bim-react-release",
      candidateReceipt:"7".repeat(64), candidateDigest:sourceCut, laneDigest:"sha256:"+"8".repeat(64),
      laneRoot:work, workspace:work, state:work, raw:work, storeReceipt:join(work,"store.json"), storeReceiptSha256:"9".repeat(64),
      compiler:{sourceRoot:work, provenance:join(work,"compiler.json"), provenanceSha256, componentSha256, componentReceiptSha256:hash(text(component))} };
    const buildPath=join(work,"build.json"), buildBytes=text(guardedBuild); await writeFile(buildPath,buildBytes);
    const buildPin={path:buildPath,sha256:hash(buildBytes)};
    await mkdir(join(evidence,"gaps-views"));
    const shot=join(evidence,"gaps-views","01-outliner-open-view.png"), png=Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+a0AAAAABJRU5ErkJggg==","base64"); await writeFile(shot,png);
    const suppliedVisuals=[{group:"gaps-views",check:"outliner-open-view",look:"Synthetic fixture",screenshot:shot,sha256:hash(png)}];
    const { reports: gapReports, checks: visualChecks, suiteSha256 }=await writeGapReportFixtureV1(evidence,suppliedVisuals);
    const visualManifest={status:"pending",checks:visualChecks,reports:gapReports}; const manifestText=text(visualManifest); await writeFile(join(evidence,"visual-review.json"),manifestText);
    const scenarios=[...scenariosV1.filter(x=>x.name!=="house"),...houseExportPhasesV1,...optionalScenariosV1].map(x=>x.name);
    const browser=pagesBrowserProofV1({candidateSha256,componentSha256,sourceCut,provenanceSha256,releaseSha256,visualManifestSha256:hash(manifestText), suiteSha256, scenarios});
    const browserText=text(browser), visual={schema:"semio.bim.pages-visual-verdict/v1",candidateSha256,browserProofSha256:hash(browserText),visualManifestSha256:hash(manifestText),reviewer:"synthetic-fixture",checks:visualManifest.checks.map(({look,...x})=>({...x,result:"pass"}))};
    const reports: Record<string,string>={}; for(const model of ["house","office","empty"]) {const data=text(speedReport(model)); reports[model]=hash(data); await writeFile(join(evidence,model+".json"),data);}
    const speed=bimSpeedProofV1({candidateSha256,componentSha256,sourceCut,provenanceSha256,releaseSha256,suiteSha256},reports);
    const cohorts=await expectedUpgradeCohortPinsV1(baseline,checkout);
    const upgrade={schema:"bim-pages-upgrade-proof/v1",candidateSha256,releaseSha256,baselineSha256,cohorts:cohorts.map((x:any)=>({cohort:x.cohort,oldReleaseSha256:x.oldReleaseSha256,results:["en","de"].map(language=>({language,asset:x.asset,checks:[...before,"the drawing survives the update",...after].map(name=>({name,pass:true}))}))}))};
    const values: Record<string,any> = {browser,visual,speed,upgrade};
    const buildBundle=async () => { const records: Record<string,unknown>={}; for(const [kind,value] of Object.entries(values)){const data=text(value), path=kind+".json"; await writeFile(join(evidence,path),data); records[kind]={path,sha256:hash(data)};} const bytes=text({schema:"semio.bim.pages-acceptance-bundle/v1",records}); const path=join(evidence,"bundle.json"); await writeFile(path,bytes); return {path,sha256:hash(bytes),build:buildPin}; };
    const snapshot=async () => { const result: Record<string,string>={}; const walk=async (dir:string,prefix="")=>{for(const entry of await readdir(dir,{withFileTypes:true})){if(!prefix && entry.name===".git")continue;const rel=prefix?prefix+"/"+entry.name:entry.name; if(entry.isDirectory())await walk(join(dir,entry.name),rel);else result[rel]=hash(await readFile(join(dir,entry.name)));}};await walk(checkout); assert.equal((await readdir(work)).includes("p.publishing"), false); result[".git/index"]=hash(await readFile(join(checkout,".git/index"))); result[".git/HEAD"]=git(checkout,"rev-parse","--verify","HEAD");return result;};
    const original=await snapshot(), originalValues=structuredClone(values);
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
    await installBimPages(candidate,checkout,baselinePath,baselineSha256,candidateSha256,true,undefined,valid);
    for(const [path,value] of incoming) assert.deepEqual(await readFile(join(checkout,path)),Buffer.from(value),path);
    for(const path of ["CNAME","README.md",oldAsset,currentAsset]) assert.deepEqual(await readFile(join(checkout,path)),Buffer.from(current[path]!));
    assert.equal(hash(await readFile(join(checkout,".git/index"))),hash(index)); assert.equal(git(checkout,"rev-parse","--verify","HEAD"),head);
    assert.equal((await readdir(work)).includes("p.publishing"),false);
    console.log("PASS: tampered evidence and an interrupted publication refused without mutation; explicit recovery and synthetic install verified");
  } finally { await Promise.all([work,candidate].map(path=>rm(path,{recursive:true,force:true}))); }
}
if(import.meta.main) await rehearsePagesAcceptanceV1();
