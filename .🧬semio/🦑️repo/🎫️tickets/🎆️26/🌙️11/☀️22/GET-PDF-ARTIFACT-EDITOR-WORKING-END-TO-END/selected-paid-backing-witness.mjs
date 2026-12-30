import fs from "node:fs";
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = new URL(".",import.meta.url);
const read = name => fs.readFileSync(new URL(name,root),"utf8");
const fixture = JSON.parse(read("selected-paid-backing-cases.json"));
const db = new DatabaseSync(":memory:");
const funded = db.prepare("SELECT ($items >= 1 AND $depth >= 1 AND $fuel >= 1 AND $available >= 32 * $count AND NOT $cancelled AND NOT $yielding) AS admitted");
const cases = fixture.map(row => {
  const grant = {count:row.count,items:row.items,depth:row.depth,fuel:row.fuel};
  assert.equal(Boolean(funded.get({...grant,available:row.capacity,cancelled:Number(row.cancelled),yielding:Number(row.yielding)}).admitted),row.born);
  const retires = Boolean(funded.get({...grant,available:row.release,cancelled:0,yielding:0}).admitted);
  assert.equal(!row.born || retires,row.retired);
  return "Case{" + Object.entries(row).map(([field,value])=>field.replace(/[A-Z]/g,match=>"_"+match.toLowerCase())+":"+value).join(",") + "}";
});
const publishes = db.prepare("SELECT ($admitted = $source AND $posted) AS accepted");
const publications = JSON.parse(read("selected-paid-backing-publication-cases.json")).map(row => {
  assert.equal(Boolean(publishes.get({ admitted: row.admitted, source: row.source, posted: Number(row.posted) }).accepted),row.accepted);
  return "PublicationCase{" + Object.entries(row).map(([field,value])=>field+":"+value).join(",") + "}";
});
const hostLayout = fs.readFileSync("🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/🛂️allocation/🧺️backing/🦀️.rs","utf8");
const first = hostLayout.indexOf("use crate::");
const last = hostLayout.indexOf("/// 🔤",first);
assert.ok(first >= 0 && last > first);
const layout = hostLayout.slice(first,last).replace("use crate::{ValueError,ValueRefusalKind};","use crate::semio_framework_value::{ValueError,ValueRefusalKind};");
const template = read("selected-paid-backing-witness.rs");
const binary = fileURLToPath(new URL("🗑️generated/selected-paid-backing-witness",root));
const source = template.replace("/*EXACT_LAYOUT*/",layout).replace("/*IMPLEMENTATION*/",read("selected-media-paid-effect-backing.rs")).replace("/*FIXTURES*/",cases.join(",\n")).replace("/*PUBLICATIONS*/",publications.join(",\n"));
const built = spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2024","-o",binary,"-"],{input:source,encoding:"utf8"});
if (built.status !== 0) throw Error(built.stderr || built.error);
const checked = spawnSync(binary,[],{encoding:"utf8"});
if (checked.status !== 0) throw Error(checked.stderr || checked.error);
console.log(checked.stdout.trim());
