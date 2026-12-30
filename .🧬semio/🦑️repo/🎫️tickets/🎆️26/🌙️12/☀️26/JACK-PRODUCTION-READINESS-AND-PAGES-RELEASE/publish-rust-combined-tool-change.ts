import assert from "node:assert/strict";
import {lstat,mkdir,readFile,writeFile} from "node:fs/promises";
import {dirname,join,relative} from "node:path";
import {landChangesetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const root=process.cwd(),ticket=import.meta.dirname,stage=join(ticket,"🗑️generated","od");
const tested="20261229T161615318Z-70894-xwxx1q",report=join(root,".cache/f/runs",tested);
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change";
const expected=new Map(Object.entries({
 "🌬️fanout/🟦️.ts":"52373de260f54508428a5dde78c1e7c7bf5550626422635f72d4a13c6c6d8443",
 "🔣️.json":"877f8781589024acbe0af145a037475c0f552d99818ecf52252f9b30297241b1",
 "🚦️gate/🟦️.ts":"74f29353bd9a4a3710e3a30c17e7ed38a0ac5c558ab532593ff60fd43371f0f5",
 "🧪️tests/🌊️waves/🔣️.json":"99cc25a7952e065488efa5f9ccf00f9f20304939a26de9889ee42cae1b9eba7e",
 "🧪️tests/🌊️waves/🚦️.test.ts":"c2e93442b9aa6850d64e1f05daf02f45795d7f4de29b1e76fc52d8fbf654bc6f",
 "🧪️tests/🌊️waves/🟦️.test.ts":"7f57aed5a7cdd90c66e2e8fb33db3c3c3a0d3ada1a853c11f07cc9b3ef18b812",
 "🧬️schema/🔣️.json":"a61d90bda3c1ed7a4acc6f3ab5e2016a9d746b6903699af42e6aea9c1cf9c8a7",
 "🚦️gate/🏇️hedge/🟦️.ts":"ade752ad962b6b0fa80954a2fd13450cd6b8414c57fb4553a8bfeaf16170d608",
 "🧪️tests/🏇️hedge/overlay-custody.json":"a5500a62cfa7d92a05cb759207c067eafbc9b1769a06fbd12d2a8a616ff9ec37",
 "🧪️tests/🏇️hedge/overlay-custody.test.ts":"5d1d4d081bf1d5037c3a674c714e28b8ca55a8e952f68ce4af9aeea877cac501"
}).map(([path,digest])=>[base+"/"+path,digest]));
const sha=(data:Uint8Array)=>new Bun.CryptoHasher("sha256").update(data).digest("hex");
async function physical(path:string):Promise<string|null>{
 try{assert((await lstat(path)).isFile(),path);return sha(await readFile(path));}
 catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}
}
const record=JSON.parse(await readFile(join(report,"run.json"),"utf8"));
assert.equal(record.id,tested);
const command="repo tools exec --light bun -- "+relative(root,join(ticket,"rust-combined-test-held.ts"));
assert.equal(record.command,new TextDecoder().decode(Buffer.from(command).subarray(0,200),{stream:true}));
assert.equal(record.state,"finished","Exact held-overlay test has not succeeded");
assert.equal(record.exitCode,0);
assert.match(await readFile(join(report,"output.log"),"utf8"),/19 pass\n 0 fail\n 251 expect\(\) calls/u);
assert.equal(await physical(join(stage,"stage.json")),"8fdf1cd34d80850288e26d4cbd557d4111445a9944299b34a5551bbd0a1b91f7");
const changes=landChangesetV1(stage).entries;
assert.equal(changes.length,expected.size);
for(const row of changes){assert.equal(row.op,"write");assert(expected.has(row.path),row.path);assert.equal(row.after,expected.get(row.path),row.path);}
const workspace=base.split("/🦀️rust-change")[0]+"/🚉️land/🔬️gates/🦀️workspace/🟦️.ts";
async function verify(applied:boolean){
 assert.equal(await physical(join(root,workspace)),"c1668afb7d1cf52099fb70afb53139546afea89262b033dcee113003fd8238bb");
 for(const row of changes){
  assert.equal(await physical(join(stage,"tree",row.path)),row.after,row.path);
  assert.equal(await physical(join(root,row.path)),applied?row.after:row.base,row.path);
 }
}
await verify(false);
const args=process.argv.slice(2);
assert(args.length===0||(args.length===1&&args[0]==="--publish"));
if(args[0]==="--publish"){
 const env={...process.env};delete env.SEMIO_RUN_ID;delete env.SEMIO_RUN_DIRECTORY;
 const repo=async(...args:string[])=>{const task=Bun.spawn(["repo","land","change",...args],{cwd:root,env,stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await task.exited,0,args.join(" "));};
 await repo("begin",...changes.map(row=>row.path));
 await verify(false);
 for(const row of changes){
  const destination=join(root,row.path);
  await mkdir(dirname(destination),{recursive:true});
  await writeFile(destination,await readFile(join(stage,"tree",row.path)),{flag:row.base===null?"wx":"w"});
 }
 await verify(true);
 await repo("publish");
 await verify(true);
}
console.log(JSON.stringify({verified:true,tested,files:changes.length,published:args[0]==="--publish"}));
