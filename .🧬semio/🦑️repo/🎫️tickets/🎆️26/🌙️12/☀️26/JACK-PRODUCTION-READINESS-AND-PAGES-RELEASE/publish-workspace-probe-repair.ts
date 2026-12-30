import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";

const root=process.cwd();
const stage=join(import.meta.dirname,"🗑️generated","o2");
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const testId="20261229T154120268Z-84605-663o4i";
const testRoot=join(root,".cache/f/runs",testId);
const record=JSON.parse(await readFile(join(testRoot,"run.json"),"utf8"));
assert.equal(record.id,testId);
assert.equal(record.state,"finished");
assert.equal(record.exitCode,0);
assert((await readFile(join(testRoot,"output.log"),"utf8")).includes("15 pass\n 0 fail\n 50 expect() calls"));
const manifest=await readFile(join(stage,"stage.json"));
assert.equal(hash(manifest),"eeb75dc774eec8aafd8ac2f476d2f8cbd65bae289c60c6189e792a64dfa8a078");
const {bases,deletes}=JSON.parse(manifest.toString("utf8")) as {bases:Record<string,string>;deletes:readonly string[]};
assert.deepEqual(deletes,[]);
const expected=[
 "f80f1b0d2597b2400e368952698e46e8de22369da6d7005a8fe09f53126fe2b1",
 "3854d7de1c93394c94b0fc912031fe2a87d0b0ed6d967af63ea26aad5ae1f39a",
];
assert.equal(Object.keys(bases).length,expected.length);
const changes=await Promise.all(Object.entries(bases).map(async ([path,base],index)=>{
 const bytes=await readFile(join(stage,"tree",path));
 assert.equal(hash(bytes),expected[index],path);
 return {path,base,bytes};
}));
async function verify(home:(change:typeof changes[number])=>string) {
 for(const change of changes)assert.equal(hash(await readFile(join(root,change.path))),home(change),change.path);
}
async function repo(args:string[]) {
 const env={...process.env};
 delete env.SEMIO_RUN_ID;
 delete env.SEMIO_RUN_DIRECTORY;
 const child=Bun.spawn(["repo",...args],{cwd:root,env,stdin:"ignore",stdout:"inherit",stderr:"inherit"});
 assert.equal(await child.exited,0,args.join(" "));
}
await verify(change=>change.base);
if(process.argv[2]==="--check")assert.equal(process.argv.length,3);
else {
 assert.equal(process.argv.length,2);
 await repo(["land","change","begin",...changes.map(change=>change.path)]);
 await verify(change=>change.base);
 for(const change of changes)await writeFile(join(root,change.path),change.bytes);
 await verify(change=>hash(change.bytes));
 await repo(["land","change","publish"]);
 await verify(change=>hash(change.bytes));
}
console.log(JSON.stringify({stage:"o2",tested:testId,paths:changes.length,published:process.argv[2]!=="--check"}));
