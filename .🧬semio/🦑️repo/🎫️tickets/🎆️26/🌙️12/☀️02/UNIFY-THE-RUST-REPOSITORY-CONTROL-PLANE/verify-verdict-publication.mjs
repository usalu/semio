import { pathToFileURL } from "node:url";
import { resolve, join, dirname } from "node:path";
import { mkdtempSync, writeFileSync, readFileSync, rmSync, readdirSync } from "node:fs";
import assert from "node:assert/strict";
const command = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/🟦️.ts");
const {writeTestFileVerdictV1} = await import(pathToFileURL(command));
const [mode, file, index] = process.argv.slice(2);
const verdict = i => JSON.stringify({i, body: String(i).repeat(256 * 1024)});
if (mode === "writer") {
  for (let round=0; round<10; round++) writeTestFileVerdictV1(file,verdict(Number(index)));
} else {
  const work = mkdtempSync(join(dirname(Bun.main),"🗑️generated","verdict-"));
  const file = join(work,"result.json");
  try {
    writeFileSync(file+".part","unrelated");
    writeTestFileVerdictV1(file,verdict(0));
    assert.equal(readFileSync(file+".part","utf8"),"unrelated");
    const writers = Array.from({length:6},(_,i)=>Bun.spawn([process.execPath,Bun.main,"writer",file,String(i)],{stdout:"ignore",stderr:"inherit"}));
    assert.deepEqual(await Promise.all(writers.map(w=>w.exited)),Array(6).fill(0));
    const data=readFileSync(file,"utf8");
    assert.equal(data,verdict(JSON.parse(data).i));
    assert.deepEqual(readdirSync(work).sort(),["result.json","result.json.part"]);
    console.log("Six writers published 60 intact verdicts and preserved the neighboring file.");
  } finally { rmSync(work,{recursive:true,force:true}); }
}
