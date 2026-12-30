import fs from "node:fs";
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = new URL(".",import.meta.url);
const staged = fs.readFileSync(new URL("🗑️generated/selected-publication-composed.rs",root),"utf8");
const first = staged.indexOf("pub(super) fn publish_turn_result<");
assert.ok(first >= 0);
const implementation = staged.slice(first).replace("pub(super) fn","fn");
const rows = JSON.parse(fs.readFileSync(new URL("selected-paid-publication-cases.json",root),"utf8"));
const db = new DatabaseSync(":memory:");
const reference = db.prepare("WITH phases(name,position) AS (VALUES ('stage',1),('prepare',2),('seal',3),('finish',4),('commit',5),('publish',6)), boundary(n) AS (SELECT coalesce((SELECT position FROM phases WHERE name=$stop),6)) SELECT (SELECT group_concat(name,',') FROM (SELECT name FROM phases WHERE position <= boundary.n ORDER BY position)) AS phases, CASE WHEN n=6 THEN $before + $work END AS receipt FROM boundary");
const cases = rows.map(row => {
  const oracle = reference.get({stop:row.refuse,before:row.initial,work:row.preparation});
  assert.equal(oracle.receipt,row.published);
  assert.equal(oracle.phases + (row.handedBack ? ",handback" : ""),row.events);
  return "(" + [JSON.stringify(row.refuse),row.initial,row.preparation,row.published === null ? "None" : "Some(" + row.published + ")",JSON.stringify(row.events),row.handedBack].join(",") + ")";
});
const template = fs.readFileSync(new URL("selected-paid-publication-witness.rs",root),"utf8");
const binary = fileURLToPath(new URL("🗑️generated/selected-paid-publication-witness",root));
const source = template.replace("/*IMPLEMENTATION*/",implementation).replace("/*FIXTURES*/",cases.join(",\n"));
const built = spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2024","-o",binary,"-"],{input:source,encoding:"utf8"});
if (built.status !== 0) throw Error(built.stderr || built.error);
const checked = spawnSync(binary,[],{encoding:"utf8"});
if (checked.status !== 0) throw Error(checked.stderr || checked.error);
console.log(checked.stdout.trim());
