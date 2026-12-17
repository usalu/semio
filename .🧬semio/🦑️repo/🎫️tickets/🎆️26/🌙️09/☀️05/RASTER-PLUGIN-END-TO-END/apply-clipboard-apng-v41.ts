import assert from "node:assert/strict";
import { readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { buildV41SourcesV1 } from "./clipboard-apng-v41-candidate.ts";
import { buildPasteAnimatedPublication } from "./clipboard-animated-publication-candidate.ts";

const directory = import.meta.dir;
const generated = join(directory, "🗑️generated");
const stem = "clipboard-apng-v41-release";
const digest = (data: Uint8Array | string) => new Bun.CryptoHasher("sha256").update(data).digest("hex");
const fileHash = (path: string) => digest(readFileSync(path));
const packagePath = join(directory, "clipboard-apng-v41-package.ts");
assert.equal(fileHash(packagePath), "8dc28de28b5b4fc117fcb3878ab09fb2d43878bb569f4447362e6322bf28aaf1");
const browserRun = process.argv.find(arg => arg.startsWith("--browser="))?.slice("--browser=".length);
assert(browserRun && /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(browserRun), "Exact mounted package run is required");
const runDir = join(".cache/f/runs", browserRun);
const run = await Bun.file(join(runDir, "run.json")).json();
assert.equal(run.id, browserRun);
assert.equal(run.exitCode, 0);
assert(run.command.includes("clipboard-apng-v41-package.ts"));
const log = await Bun.file(join(runDir, "output.log")).text();
assert(log.includes("[CLIPBOARD APNG V4.1] four actual scenarios completed http://127.0.0.1:6198/?plugin=raster&example=demo"));
assert.equal(log.split("[APNG IMPORT] explicit refusal, unchanged pixels and history passed").length - 1, 2);
for (const language of ["en", "de"]) assert(log.includes("[CLIPBOARD APNG] localized refusal, actor recovery, valid Paste and exact Undo/Redo passed " + language));

const verify = Bun.spawn(["repo","tools","exec","--light","bun","--",packagePath,"--reuse-web","--verify-web"], {
  stdin: "ignore", stdout: "inherit", stderr: "inherit", env: {...Bun.env, SEMIO_LANGUAGE:"en"},
});
assert.equal(await verify.exited, 0, "Artifact, compiler or web proof failed verification");
const proof = await Bun.file(join(generated,stem+"-proof.json")).json();
assert.equal(proof.candidate,"clipboard-apng-v41");
assert.equal(proof.port,6198);
const baseRows = new Map<string,{base:string;sha256:string}>(proof.candidates.map((row:any) => [row.path,row]));
const v4=await buildPasteAnimatedPublication();
const expected=new Map([...v4,...await buildV41SourcesV1(v4)]);
assert.equal(expected.size,6);
const rows = [...expected].map(([path,value]) => {
  const prior = readFileSync(path,"utf8");
  const expected = baseRows.get(path);
  assert(expected);
  assert.equal(digest(prior),expected.base,"Live source drift: "+path);
  assert.equal(digest(value),expected.sha256,"Candidate input drift: "+path);
  assert.equal(fileHash(join(generated,"a16","tree",path)),expected.sha256,"Warm stage source drift: "+path);
  return { path, before:prior, after:value, base:expected.base, sha256:expected.sha256 };
});
console.log("Verified mounted V4.1 package and six exact live source preimages", browserRun);
if (!process.argv.includes("--apply")) process.exit(0);

const stamp = Date.now()+"-"+process.pid;
const journal = join(generated,"clipboard-apng-v41-live-"+stamp+".json");
const recovery = JSON.stringify({receipt:proof.receiptSha256,artifact:proof.artifactSha256,browserRun,rows})+"\n";
writeFileSync(journal,recovery,{flag:"wx"});
assert.equal(readFileSync(journal,"utf8"),recovery);
const staged = rows.map((row,index) => {
  const temporary = join(generated,"v41-"+stamp+"-"+index);
  assert(temporary.length<=256 && resolve(row.path).length<=256);
  writeFileSync(temporary,row.after,{flag:"wx",mode:statSync(row.path).mode&0o777});
  assert.equal(fileHash(temporary),row.sha256);
  return {...row,temporary};
});
for(const row of staged) assert.equal(fileHash(row.path),row.base,"Live source changed before promotion: "+row.path);
const installed: typeof staged = [];
try {
  for (const row of staged) {
    assert.equal(fileHash(row.path),row.base,"Live source changed during promotion: "+row.path);
    renameSync(row.temporary,row.path);
    installed.push(row);
    assert.equal(fileHash(row.path),row.sha256);
  }
} catch(error) {
  for (const row of installed.reverse()) {
    if (fileHash(row.path)!==row.sha256) continue;
    const restoration=row.temporary+".r";
    writeFileSync(restoration,row.before,{flag:"wx",mode:statSync(row.path).mode&0o777});
    if (fileHash(row.path)===row.sha256) renameSync(restoration,row.path);
  }
  throw error;
}
console.log("Promoted six V4.1 sources with checked originals and recovery journal",journal);
