import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {mkdir} from "node:fs/promises";
import assert from "node:assert/strict";
import Ajv from "ajv";
const ticket=dirname(fileURLToPath(import.meta.url));
const lane=join(ticket,"🗑️generated/n1/debug/build");
const dir=join(ticket,"🗑️generated/cold-plan-wire");
await mkdir(dir,{recursive:true});
const base=await Bun.file(join(ticket,"archive-plan-wire.rs")).text();
const extra=await Bun.file(join(ticket,"cold-pair-plan-wire.rs")).text();
const fixture=`
fn main() {
    let op=(1u64<<63)|23;
    println!("{}",std::str::from_utf8(PlanBytes::cold_pair_root(op,0,[42;32],4,1).unwrap().as_bytes()).unwrap());
    println!("{}",std::str::from_utf8(PlanBytes::cold_pair_complete(op,1).unwrap().as_bytes()).unwrap());
    assert!(PlanBytes::cold_pair_complete(1u64<<63,0).is_err());
    assert!(PlanBytes::cold_pair_complete(op,1025).is_err());
    assert!(PlanBytes::cold_pair_root(op,0,[0;32],4,2).is_err());
    assert!(PlanBytes::complete(op,0).is_err());
}
`;
const src=join(dir,"main.rs");
await Bun.write(src,base+"\n"+extra.replace(/^\/\/!.*\n/,"")+"\n"+fixture);
const dirs=new Set(), artifacts=new Map();
for await(const p of new Bun.Glob("**/*.{rlib,rmeta,dylib}").scan({cwd:lane,absolute:true})){dirs.add(dirname(p));artifacts.set(p.split("/").at(-1),p)}
const value=artifacts.get("libsemio_framework_value-af166ff9919b9912.rlib");
if(!value)throw Error("Missing exact native value artifact");
const rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc";
const output=join(dir,"cold-plan");
const metadata=artifacts.get("libsemio_framework_value-af166ff9919b9912.rmeta");
if(!metadata)throw Error("Missing exact native value metadata");
const args=[rustc,"--edition=2021",src,"--extern","semio_framework_value="+metadata,"--extern","semio_framework_value="+value,...Array.from(dirs,d=>["-L","dependency="+d]).flat(),"-o",output];
const compile=Bun.spawnSync(args,{stdout:"inherit",stderr:"inherit"});
if(compile.exitCode)process.exit(compile.exitCode);
const run=Bun.spawnSync([output],{stdout:"pipe",stderr:"inherit"});
if(run.exitCode)process.exit(run.exitCode);
const [root,done]=new TextDecoder().decode(run.stdout).trim().split("\n").map(JSON.parse);
const schema=await Bun.file(join(ticket,"cold-pair-blob-plan.schema.json")).json();
const validate=new Ajv().compile(schema);
assert(validate(root));assert(validate(done));
assert.deepEqual(root,{kind:"root",operation:((1n<<63n)|23n).toString(),ordinal:0,root:"2a".repeat(32),size:4,pages:1});
assert.deepEqual(done,{kind:"complete",operation:root.operation,roots:1});
console.log("Actual Rust cold-pair packets match independent JSON/schema oracle.");
