/** 🔏️ Independently checks the read-only checkout passed to the Linux managed installer. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync,readlinkSync,realpathSync} from "node:fs";
import {join} from "node:path";

const [root,manifest,expected]=process.argv.slice(2);
const digest=bytes=>createHash("sha256").update(bytes).digest("hex");
const receipt=readFileSync(manifest);
assert.equal(digest(receipt),expected);
const {version,files}=JSON.parse(receipt);
assert.equal(version,1);
assert(files.length>0&&files.length<=200000);
const found=new Set();
let documentation;
for(const row of files){
 assert(typeof row.path==="string"&&row.path.split("/").every(part=>part&&part!=="."&&part!==".."));
 const path=join(root,row.path);
 assert(path.length<=256&&!found.has(row.path));
 found.add(row.path);
 const facts=lstatSync(path);
 if(row.link!==undefined){
  assert(facts.isSymbolicLink());
  assert.equal(readlinkSync(path),row.link);
  continue;
 }
 assert(facts.isFile()&&facts.size===row.bytes&&(facts.mode&0o7777)===row.mode);
 assert.equal(realpathSync(path),path);
 const hash=digest(readFileSync(path));
 assert.equal(hash,row.sha256,row.path);
 if(row.path==="AGENTS.md")documentation=hash;
}
assert(documentation&&found.has("Cargo.lock")&&found.has("Cargo.toml")&&found.has("package.json"));
console.log("SEMIO_LINUX_IMMUTABLE_SOURCE_VERIFIED",expected,files.length,documentation);
