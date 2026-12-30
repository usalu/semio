/** ⛽️ Verifies the authored retirement work quote and frozen-source method availability. */
import * as assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";

const leaf = "🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical";
const witness = await Bun.file(join(leaf,"🧪️tests","⛽️step-work.json")).json();
const source = await Bun.file(join(process.argv[2] ?? ".",leaf,"🦀️.rs")).text();
function item(marker: string): string {
  const offset = source.indexOf(marker);
  assert.ok(offset >= 0, marker);
  let braces = 0;
  let end = source.indexOf("{", offset);
  do {
    if (source[end] === "{") braces++;
    if (source[end] === "}") braces--;
    end++;
  } while (braces && end < source.length);
  assert.equal(braces,0,marker);
  return source.slice(offset,end);
}
const temp = join(import.meta.dir,"🗑️generated","step-work");
await mkdir(temp,{recursive:true});
const rows = witness.rows.map(({copyBytes,capacityBytes,releaseBytes,depth}: {
  copyBytes:number;capacityBytes:number;releaseBytes:number;depth:number;
}) => `RetirementDemand {copy_bytes:${copyBytes},capacity_bytes:${capacityBytes},release_bytes:${releaseBytes},depth:${depth}}`);
const rust = [
  item("pub struct RetirementDemand"),
  source.includes("impl RetirementDemand {") ? item("impl RetirementDemand") : "",
  `fn main(){ for demand in [${rows}] { println!("{}", demand.step_work()); } }`,
].join("\n");
await Bun.write(join(temp,"main.rs"),rust);
const binary = join(temp,process.platform==="win32"?"step.exe":"step");
const compile = Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2021",join(temp,"main.rs"),"-o",binary],{stdout:"inherit",stderr:"pipe"});
assert.equal(compile.exitCode,0,compile.stderr.toString());
const checked=Bun.spawnSync([binary],{stdout:"pipe",stderr:"inherit"});
assert.equal(checked.exitCode,0);
const work=checked.stdout.toString().trim().split("\n").map(Number);
assert.equal(work.length,witness.rows.length);
for (const [index,row] of witness.rows.entries()) {
  const oracle=BigInt(row.copyBytes)+BigInt(row.depth)+1n;
  assert.equal(oracle,BigInt(row.work));
  assert.equal(work[index],row.work);
  assert.ok(work[index]!<=Math.ceil(witness.turnFuel/2));
}
console.log("Retained storage work quotes agree with all five independent fixture calculations.");
