/** 🧪 Compile and exercise the ticket-only list matcher against neutral cases. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {readFileSync, mkdirSync} from "node:fs";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(here,"data-validation-list-cases.json"),"utf8"));
const out = join(here,"🗑️generated","list-prototype"); mkdirSync(out,{recursive:true});
const cargoHome = process.env.CARGO_HOME ?? join(process.env.HOME ?? process.env.USERPROFILE ?? "", ".cargo");
const rustc = join(cargoHome, "bin", process.platform === "win32" ? "rustc.exe" : "rustc");
const exe = join(out,process.platform === "win32" ? "list-prototype.exe" : "list-prototype");
const build = spawnSync(rustc,["+nightly-2026-07-20","--edition=2024",join(here,"data-validation-list-prototype.rs"),"-o",exe],{encoding:"utf8",timeout:120_000});
assert.equal(build.status,0,build.stderr || String(build.error));
for (const test of fixture.cases) {
  const args=[test.formula1,test.draft.kind,test.draft.value === null ? "" : String(test.draft.value),String(test.allowBlank),String(test.showError),test.errorStyle];
  const run=spawnSync(exe,args,{encoding:"utf8",timeout:10_000});
  assert.equal(run.status,0,`${test.id}: ${run.stderr}`);
  assert.equal(run.stdout.trim(),test.expected,test.id);
}
console.log(`${fixture.cases.length} bounded list matcher cases pass; this is not an Excel evaluation oracle`);
