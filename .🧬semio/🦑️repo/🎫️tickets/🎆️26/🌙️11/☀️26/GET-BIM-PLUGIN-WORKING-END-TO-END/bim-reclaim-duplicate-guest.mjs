import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync,readdirSync,rmSync,statfsSync} from "node:fs";
import {join,resolve} from "node:path";
import {acquireResourceLease} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";

const image="/Users/ueli/.l/3f08/x/p-16c1dec9/m";
const backup=join(import.meta.dirname,"🗑️generated/browser-guest-custody");
const file="component.wasm";
const sha="fd46efb2dd740913cbcdc76cfea76ae6c98c55b438b1425d3be9b64a71f3266d";
const hash=async path=>{const stream=Bun.file(path).stream(),digest=createHash("sha256");for await(const block of stream)digest.update(block);return digest.digest("hex");};
const space=()=>{const f=statfsSync(image);return f.bavail*f.bsize;};
const run=join(image,"components/runs/wTkuBmS");
const inputs=[
  ["e4df006cb3d081140210dbe5.linked",1952760,[file]],
  ["e4df006cb3d081140210dbe5",1952762,[".semio-artifact.json",file]]
];
const directory=resolve(".cache/b/l/m/data"),signal=AbortSignal.timeout(20000),leases=[];
const before=space();
assert.ok(before<4.25*2**30,"The build no longer needs this storage recovery");
assert.equal(lstatSync(run).ino,1906621);
assert.ok(lstatSync(run).dev!==lstatSync(".").dev);
assert.equal(await hash(join(backup,file)),sha);
const receipt="cargo-unit-provenance-release-30b11876ae6c135ecb86c83f169b515c.json";
assert.equal(await hash(join(backup,receipt)),"8568c1a3d963ad41e1b52c4086134fb33800ed0b444699e3f9358368cb5f05b1");
try{
 for(const [name] of inputs)for(const kind of ["artifact-capture:","artifact:"]){
  const lease=await acquireResourceLease({directory,resource:kind+join(run,"w",name),mode:"exclusive",signal,timeoutMs:0});
  leases.push(lease);
 }
 for(const [name,inode,files] of inputs){
  const path=join(run,"w",name),info=lstatSync(join(path,file));
  assert.deepEqual(readdirSync(path).sort(),files);
  assert.ok(info.isFile()&&!info.isSymbolicLink()&&info.nlink===1);
  assert.equal(info.ino,inode);assert.equal(info.size,203867294);
  assert.equal(await hash(join(path,file)),sha);
  const owners=Bun.spawnSync(["/usr/sbin/lsof","+D",path],{stdout:"pipe",stderr:"pipe"});
  assert.equal(owners.exitCode,1);
  assert.equal(owners.stdout.toString(),"");
  assert.equal(owners.stderr.toString(),"");
 }
 for(const [name,,files] of inputs){
  const path=join(run,"w",name);
  for(const entry of files)rmSync(join(path,entry));
 }
 const after=space();
 console.log(JSON.stringify({retired:"two duplicate raw files from the unsuccessful wTkuBmS stage",before,after,reclaimed:after-before,required:4.25*2**30}));
}finally{for(const lease of leases.reverse())lease.release();}
