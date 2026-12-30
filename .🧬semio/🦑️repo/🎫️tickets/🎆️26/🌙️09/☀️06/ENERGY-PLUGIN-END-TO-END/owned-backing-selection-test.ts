import {Database} from "bun:sqlite";
import {selectOwnedBacking} from "./owned-backing-selection";
import {strict as assert} from "node:assert";
const fixture=await Bun.file(new URL("./owned-backing-selection.fixture.json",import.meta.url)).json();
const db=new Database(":memory:");
db.run("CREATE TABLE sample (unit TEXT, source TEXT, profile TEXT, attempt TEXT, observedAttempt TEXT, pid INTEGER, observedPid INTEGER, start TEXT, observedStart TEXT, boot TEXT, observedBoot TEXT, exit INTEGER, pressure INTEGER, metric TEXT, owner TEXT, bytes INTEGER)");
const names=["unit","source","profile","attempt","observedAttempt","pid","observedPid","start","observedStart","boot","observedBoot","exit","pressure","metric","owner","bytes"];
const insert=db.prepare("INSERT INTO sample VALUES ("+names.map(()=>"?").join(",")+")");
const select=db.prepare("SELECT MAX(bytes) AS value FROM sample WHERE unit=? AND source=? AND profile=? AND length(attempt)>0 AND attempt=observedAttempt AND pid>0 AND pid=observedPid AND length(start)>0 AND start=observedStart AND length(boot)>0 AND boot=observedBoot AND exit=143 AND pressure=1 AND metric=\u0027owned-backing\u0027 AND owner=\u0027qualified-warden-adapter\u0027 AND bytes>0 AND bytes<=9007199254740991");
for (const c of fixture.cases) {
  db.run("DELETE FROM sample");
  for (const s of c.samples) insert.run(...names.map(n=>typeof s[n]==="boolean"?Number(s[n]):s[n]));
  const row=select.get(c.unit.key,c.unit.source,c.unit.profile) as {value:number|null};
  const oracle=Math.max(c.baseline,row.value??0);
  assert.equal(oracle,c.expected,c.name+" SQLite");
  assert.equal(selectOwnedBacking(c.unit,c.baseline,c.samples),oracle,c.name+" selector");
}
assert.throws(()=>selectOwnedBacking(fixture.cases[0].unit,-1,[]));
console.log("Passed "+fixture.cases.length+" neutral cases against SQLite");
