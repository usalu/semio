import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
import {spawnSync} from "node:child_process";
import assert from "node:assert/strict";
const {snapshotDigestV1}=await import(pathToFileURL(join(resolve(process.argv[2]),"🟦️.ts")).href);
const hash="0".repeat(64), hashes=new Map([["run.sh",hash]]);
for(const flag of [false,true]){
 const print="18:0:1:"+(flag?"x":"-")+":";
 const python=spawnSync("python3",["-I","-c","import hashlib,sys; print('sha256:'+hashlib.sha256(b'run.sh'+bytes([0])+b'0'*64+(bytes([0])+b'x' if sys.argv[1]=='x' else b'')+bytes([10])).hexdigest())",flag?"x":"-"],{encoding:"utf8"});
 assert.equal(python.status,0); assert.equal(snapshotDigestV1(hashes,new Map([["run.sh",print]])),python.stdout.trim());
 if(!flag)assert.equal(snapshotDigestV1(hashes),python.stdout.trim());
 console.log(print,python.stdout.trim());
}
assert.throws(()=>snapshotDigestV1(hashes,new Map()));
