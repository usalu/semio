import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { buildAggregate, turnPath } from "./mounted-worker-aggregate-bundle.ts";
import fixture from "./mounted-worker-aggregate.fixture.json";

const { original, candidate } = (await buildAggregate()).get(turnPath)!;
const fixtureSource = await Bun.file(join(import.meta.dir, "mounted-worker-aggregate-fixture.rs")).text();
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "ag-"));
const rustup = Bun.spawn(["repo","tools","exec","--light","rustup","--","which","rustc"], { stdout:"pipe", stderr:"pipe" });
const [toolOutput, toolError, toolCode] = await Promise.all([new Response(rustup.stdout).text(), new Response(rustup.stderr).text(), rustup.exited]);
assert.equal(toolCode, 0, toolError);
const rustc = toolOutput.split("\n").map(line=>line.trim()).find(line=>/[/\\]rustc(?:\.exe)?$/.test(line));
assert(rustc);

function sqliteOracle(row: typeof fixture[number]) {
  const db = new Database(":memory:");
  try {
    db.exec("create table work(ordinal integer primary key, units integer, receipt integer, host_bound integer); create view prefix as select *, sum(units) over(order by ordinal) as boundary from work;");
    const add = db.query("insert into work values(?, ?, ?, ?)");
    row.jobs.forEach(([units, receipt, bound], ordinal) => add.run(ordinal, units, receipt, bound));
    const [total, hostBound] = db.query("select coalesce(max(boundary),0), min(case when host_bound=1 then boundary end) from prefix").values()[0] as [number,number|null];
    const stop = Math.min(row.limit,total,hostBound ?? total);
    const receipts = db.query("select receipt from prefix where boundary <= ? and receipt <> 0 order by ordinal").values(stop).map(([receipt])=>receipt);
    return [String(stop), String(total>stop), receipts.join(",")];
  } finally { db.close(); }
}

function compile(source: string, green: boolean) {
  const begin = source.indexOf("    let mut typed_units=0u32;");
  const end = source.indexOf("    let typed_operation_contended", begin);
  assert(begin>=0 && end>begin, "Production continuation boundary changed");
  const fragment = source.slice(begin,end);
  const typeStart = source.indexOf("#[derive(Clone, Copy)]\nstruct ContinuationUnits");
  const typeEnd = source.indexOf("/// 🌀️ Runs one reactor turn", typeStart);
  if(green) assert(typeStart>=0 && typeEnd>typeStart, "Production allowance type moved");
  const harness = fixtureSource.replace("__EXACT_PHASE__",()=>fragment)
    .replace("__CANDIDATE_TYPE__",()=>green?source.slice(typeStart,typeEnd):"")
    .replace("__RETURN_TYPE__",green?"(Option<(u32, Output)>, Scan, u32)":"(Option<(u32, Output)>, Scan)")
    .replace("__RETURN_VALUE__",green?"(output, scan, used)":"(output, scan)");
  const out = join(folder,(green?"green":"red")+(process.platform==="win32"?".exe":""));
  const result=Bun.spawnSync([rustc!,"--edition=2021","-Awarnings","-o",out,"-"],{stdin:Buffer.from(harness),stdout:"pipe",stderr:"pipe"});
  assert.equal(result.exitCode,0,result.stderr.toString());
  return out;
}

function read(binary: string, row: typeof fixture[number]) {
  const result=Bun.spawnSync([binary,String(row.limit),...row.jobs.map(job=>job.join(":"))],{stdout:"pipe",stderr:"pipe"});
  assert.equal(result.exitCode,0,result.stderr.toString());
  return result.stdout.toString().trim().split(";");
}

try {
  const red=compile(original,false), green=compile(candidate,true);
  for(const row of fixture){
    const expected=sqliteOracle(row), old=read(red,row);
    if(row.red) {
      assert(Number(old[0])>row.limit,row.name+" must reproduce renewed allowance");
      assert.notDeepEqual(old,expected,row.name+" baseline");
    } else assert.deepEqual(old,expected,row.name+" baseline boundary");
    assert.deepEqual(read(green,row),expected,row.name+" candidate boundary");
  }
  console.log("Exact continuation phase reproduced renewed allowance in "+fixture.filter(row=>row.red).length+" cases and matched "+fixture.length+" SQLite boundary and receipt oracles.");
} finally { await rm(folder,{recursive:true,force:true}); }
