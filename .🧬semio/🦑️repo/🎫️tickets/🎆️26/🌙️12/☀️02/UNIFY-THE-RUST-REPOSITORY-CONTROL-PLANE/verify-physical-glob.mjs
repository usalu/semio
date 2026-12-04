import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
const [fixture,generated]=process.argv.slice(2);
const vectors=JSON.parse(readFileSync(fixture,"utf8"));
const directory=mkdtempSync(join(generated,"glob-law-"));
try {
 for(const path of vectors.files){mkdirSync(dirname(join(directory,path)),{recursive:true});writeFileSync(join(directory,path),"");}
 for(const row of vectors.cases){
  const actual=spawnSync(join(generated,"glob-oracle"),[directory,row.pattern],{encoding:"utf8"});
  assert.equal(actual.status,0,actual.stderr);
  const found=JSON.parse(actual.stdout);
  const independent=[...new Bun.Glob(row.pattern).scanSync({cwd:directory,onlyFiles:true})].sort();
  assert.deepEqual(found.paths,independent);assert.deepEqual(independent,row.expected);assert.ok(found.visits<=row.maximumVisits);
  console.log(row.pattern,found.visits);
 }
} finally {rmSync(directory,{recursive:true,force:true});}
