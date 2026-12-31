import { publishBimProofV1 } from "./bim-proof-publication.mjs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { cp, mkdir, mkdtemp, readFile, rename, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { Database } from "bun:sqlite";
import { scenariosV1, optionalScenariosV1, houseExportPhasesV1, pagesBrowserProofV1 } from "./bim-acceptance-runner.mjs";
import { verifyPagesPendingVisualV1, verifyPagesVisualVerdictV1 } from "./bim-pages-visual-verdict.mjs";
import { preparePagesVisualChecklistV1 } from "./bim-pages-visual-authoring.mjs";
import { writeGapReportFixtureV1 } from "./bim-gap-report-fixture.mjs";

const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const bytes = value => Buffer.from(JSON.stringify(value));
const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR4AWP8DwQMQMDEAAUAPfgEADYYS7QAAAAASUVORK5CYII=", "base64");
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const vectors = JSON.parse(await readFile(new URL("./bim-pages-visual-verdict-vectors.json", import.meta.url)));
const scenarios = [...scenariosV1.filter(row => row.name !== "house"), ...houseExportPhasesV1, ...optionalScenariosV1].map(row => row.name);

async function fixture(body) {
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "verdict-"));
  try {
    await mkdir(join(dir, "gaps-views"));
    const supplied = ["outliner-open-view", "beam-curtain-handles"].map((check, index) => ({ group: "gaps-views", check, look: "Inspect this view.", screenshot: join(dir, "gaps-views", (index + 1) + "-" + check + ".png"), sha256: hash(png) }));
    for (const row of supplied) await writeFile(row.screenshot, png);
    const { reports, checks: rows, suiteSha256 } = await writeGapReportFixtureV1(dir, supplied);
    const manifestBytes = bytes({ status: "pending", checks: rows, reports });
    await writeFile(join(dir, "visual-review.json"), manifestBytes);
    const pin = "a".repeat(64);
    const proof = pagesBrowserProofV1({ candidateSha256: pin, componentSha256: "b".repeat(64), sourceCut: "c".repeat(64), provenanceSha256: "d".repeat(64), releaseSha256: "e".repeat(64), visualManifestSha256: hash(manifestBytes), suiteSha256, scenarios });
    const proofBytes = bytes(proof);
    const verdict = { schema: "semio.bim.pages-visual-verdict/v1", candidateSha256: pin, browserProofSha256: hash(proofBytes), visualManifestSha256: hash(manifestBytes), reviewer: "Test reviewer", checks: rows.map(({group, check, screenshot, sha256}) => ({group, check, screenshot, sha256, result: "pass"})) };
    const verify = (v = verdict, extra = {}) => verifyPagesVisualVerdictV1({ evidenceDir: dir, candidateSha256: pin, browserProofBytes: proofBytes, verdictBytes: bytes(v), ...extra });
    await body({dir, rows, reports, pin, proof, proofBytes, verdict, verify});
  } finally { await rm(dir, { recursive: true, force: true }); }
}

test("neutral completeness vectors agree with SQLite", async () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE expected (id TEXT PRIMARY KEY)");
    db.run("INSERT INTO expected VALUES (?), (?)", ["outliner-open-view", "beam-curtain-handles"]);
    db.run("CREATE TABLE reviewed (id TEXT, result TEXT)");
    const query = db.query("SELECT (SELECT COUNT(*) FROM reviewed) = (SELECT COUNT(*) FROM expected) AND NOT EXISTS (SELECT 1 FROM expected e WHERE (SELECT COUNT(*) FROM reviewed r WHERE r.id = e.id AND r.result = 'pass') != 1) AS ok");
    await fixture(async ({ verdict, verify }) => {
      for (const vector of vectors) {
        const checks = vector.results.map((result, i) => ({ ...verdict.checks[vector.duplicate ? 0 : i % 2], result }));
        db.run("DELETE FROM reviewed");
        for (const row of checks) db.run("INSERT INTO reviewed VALUES (?, ?)", [row.check, row.result]);
        assert.equal(Boolean(query.get().ok), vector.expected, vector.name);
        const complete = [...checks, ...verdict.checks.slice(2)];
        if (vector.expected) await verify({ ...verdict, checks: complete });
        else await assert.rejects(verify({ ...verdict, checks: complete }), undefined, vector.name);
      }
    });
  } finally { db.close(); }
});

test("rejects changed candidate, proof, manifest, screenshot, path and cancellation", async () => {
  await fixture(async ({ dir, rows, reports, pin, proof, proofBytes, verdict, verify }) => {
    await verify();
    await assert.rejects(verify(verdict, {candidateSha256: "f".repeat(64)}));
    await assert.rejects(verify(verdict, {browserProofBytes: Buffer.concat([proofBytes, Buffer.from(" ")])}));
    await assert.rejects(verify({...verdict, reviewer: ""}));
    await assert.rejects(verify({...verdict, unknown: true}));
    await assert.rejects(verify({...verdict, checks: verdict.checks.map((row, i) => i ? row : {...row, sha256: "f".repeat(64)})}));
    const incompleteProof = bytes({...proof, scenarios: proof.scenarios.slice(1)});
    await assert.rejects(verify({...verdict, browserProofSha256: hash(incompleteProof)}, {browserProofBytes: incompleteProof}));
    await writeFile(join(dir, rows[0].screenshot), Buffer.from("changed"));
    await assert.rejects(verify());
    await writeFile(join(dir, rows[0].screenshot), png);
    const controller = new AbortController(); controller.abort();
    await assert.rejects(verify(verdict, {signal: controller.signal}));
    await writeFile(join(dir, "visual-review.json"), "changed");
    await assert.rejects(verify());
    const outside = join(generated, "outside.png");
    await writeFile(outside, png);
    try {
      await rm(join(dir, rows[0].screenshot));
      await symlink(outside, join(dir, rows[0].screenshot));
      const manifestBytes = bytes({status: "pending", checks: rows, reports});
      await writeFile(join(dir, "visual-review.json"), manifestBytes);
      const newProof = bytes({...proof, visualManifestSha256: hash(manifestBytes)});
      await assert.rejects(verify({...verdict, browserProofSha256: hash(newProof), visualManifestSha256: hash(manifestBytes)}, {browserProofBytes: newProof}));
    } finally { await rm(outside, {force:true}); }
  });
});

test("refuses a stale browser suite even if every enclosing digest is reissued", async () => {
  await fixture(async ({ dir, proof, verdict, verify }) => {
    const path = join(dir, "pages-browser-suite.json");
    const original = await readFile(path);
    const changed = Buffer.from(original.toString().replace(/[a-f0-9]{64}/u, "0".repeat(64)));
    assert.notDeepEqual(changed, original);
    await writeFile(path, changed);
    await assert.rejects(verify(), /Browser acceptance suite digest differs/u);
    const reissued = bytes({ ...proof, suiteSha256: hash(changed) });
    await assert.rejects(
      verify({ ...verdict, browserProofSha256: hash(reissued) }, { browserProofBytes: reissued }),
      /Browser acceptance suite differs from the current authored suite/u,
    );
    await writeFile(path, original);
    await verify();
  });
});

test("reissued verdict cannot bless a truncated or corrupt PNG", async () => {
 await fixture(async ({dir,rows,reports,proof,verdict,verify})=>{
  const original=await readFile(join(dir, rows[0].screenshot));
  const bad=[original.subarray(0,8),original.subarray(0,30),Buffer.from(original)];
  bad[2][bad[2].length-5]^=1;
  for(const image of bad){
   await writeFile(join(dir, rows[0].screenshot),image);
   const checks=rows.map((row,index)=>index?row:{...row,sha256:hash(image)});
   const manifest=bytes({status:"pending",checks,reports});
   await writeFile(join(dir,"visual-review.json"),manifest);
   const issued=bytes({...proof,visualManifestSha256:hash(manifest)});
   const decisions=verdict.checks.map((row,index)=>index?row:{...row,sha256:hash(image)});
   await assert.rejects(verify({...verdict,browserProofSha256:hash(issued),visualManifestSha256:hash(manifest),checks:decisions},{browserProofBytes:issued}),/PNG|screenshot/i);
  }
 });
});

test("browser proof publication remains inside a live scope and rechecks visual evidence",async()=>{
 await fixture(async({dir,rows,pin,proofBytes})=>{
  const path=join(dir,"published.json"),signal=new AbortController().signal;let active=true,checks=0;
  const verify=async()=>{assert.equal(active,true);checks++;await verifyPagesPendingVisualV1({evidenceDir:dir,candidateSha256:pin,browserProofBytes:proofBytes,signal});};
  const withdraw=await publishBimProofV1(path,proofBytes,verify,signal);assert.equal(checks,2);assert.deepEqual(await readFile(path),proofBytes);
  active=false;await withdraw();await assert.rejects(readFile(path),{code:"ENOENT"});active=true;checks=0;
  await assert.rejects(publishBimProofV1(path,proofBytes,async()=>{if(++checks===2)await writeFile(join(dir, rows[0].screenshot),"forged");await verifyPagesPendingVisualV1({evidenceDir:dir,candidateSha256:pin,browserProofBytes:proofBytes,signal});},signal));
  await assert.rejects(readFile(path),{code:"ENOENT"});
 });
});

test("byte-identical visual proof remains valid after evidence relocation", async () => {
 await fixture(async ({dir,pin,proofBytes,verdict}) => {
  const parent = await mkdtemp(join(generated,"move-")), moved = join(parent,"evidence");
  try {
   await cp(dir,moved,{recursive:true});
   const result = await verifyPagesVisualVerdictV1({evidenceDir:moved,candidateSha256:pin,browserProofBytes:proofBytes,verdictBytes:bytes(verdict)});
   assert.deepEqual(result,verdict);
   const checklist = await preparePagesVisualChecklistV1({evidenceDir:moved,candidateSha256:pin,browserProofBytes:proofBytes});
   assert.equal(checklist.checks[0].screenshotPath,join(moved,verdict.checks[0].screenshot));
   assert.deepEqual(await readFile(checklist.checks[0].screenshotPath),png);
  } finally { await rm(parent,{recursive:true,force:true}); }
 });
});

test("relocated visual inventory refuses noncanonical screenshot paths even when repinned", async () => {
 const paths = JSON.parse(await readFile(new URL("./bim-visual-relative-path.cases.json", import.meta.url)));
 const db = new Database(":memory:");
 try {
  const oracle = db.query("select (?1 = ?2) as valid");
  await fixture(async ({dir,rows,reports,pin,proof}) => {
   for (const row of paths) {
    assert.equal(Boolean(oracle.get(row.path, "gaps-views/1-outliner-open-view.png").valid), row.valid);
    const checks=rows.map((entry,index)=>index?entry:{...entry,screenshot:row.path});
    const manifest=bytes({status:"pending",checks,reports});
    await writeFile(join(dir,"visual-review.json"),manifest);
    const issued=bytes({...proof,visualManifestSha256:hash(manifest)});
    const verify=verifyPagesPendingVisualV1({evidenceDir:dir,candidateSha256:pin,browserProofBytes:issued});
    if(row.valid) await verify;
    else await assert.rejects(verify);
   }
  });
 } finally { db.close(); }
});

test("a symlinked scenario directory is rejected after relocation", async () => {
 await fixture(async ({dir,pin,proofBytes}) => {
  const parent=await mkdtemp(join(generated,"move-")),moved=join(parent,"evidence");
  try {
   await cp(dir,moved,{recursive:true});
   const scenario=join(moved,"gaps-views"),alias=join(moved,"views-copy");
   await rename(scenario,alias);
   await symlink(alias,scenario,"dir");
   await assert.rejects(verifyPagesPendingVisualV1({evidenceDir:moved,candidateSha256:pin,browserProofBytes:proofBytes}),/symlink/i);
  } finally { await rm(parent,{recursive:true,force:true}); }
 });
});

test("the evidence root itself must be physical", async () => {
 await fixture(async ({dir,pin,proofBytes}) => {
  const parent=await mkdtemp(join(generated,"alias-")),alias=join(parent,"evidence");
  try {
   await symlink(dir,alias,"dir");
   await assert.rejects(verifyPagesPendingVisualV1({evidenceDir:alias,candidateSha256:pin,browserProofBytes:proofBytes}),/symlink/i);
  } finally { await rm(parent,{recursive:true,force:true}); }
 });
});
