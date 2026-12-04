import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {constants,copyFileSync,mkdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [binary,source]=process.argv.slice(2);
const dir=join(import.meta.dir,"🗑️generated/sealed-comparison");
mkdirSync(dir,{recursive:true});
const cut=join(dir,"manifest.json");
copyFileSync(source!,cut,constants.COPYFILE_FICLONE);
const {entries,open}=JSON.parse(readFileSync(cut,"utf8"));
assert.equal(open,false);
const code="import hashlib,json,sys; rows=json.load(open(sys.argv[1]))['entries']; h=hashlib.sha256();\nfor path in sorted(rows): h.update(path.encode()+bytes([0])+rows[path][1].encode()+bytes([10]))\nprint('sha256:'+h.hexdigest())";
const oracle=spawnSync("python3",["-I","-c",code,cut],{encoding:"utf8"});
assert.equal(oracle.status,0,oracle.stderr);
const {snapshotSealedDigestV1}=await import(pathToFileURL(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧮️digest/🟦️.ts")).href);
for(const native of [true,false,false,true,true,false]){
 if(native)process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=binary;
 else delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;
 const start=performance.now(),row=await snapshotSealedDigestV1(cut,entries);
 const ms=performance.now()-start;
 assert.equal(row.digest,oracle.stdout.trim());assert.equal(row.files,Object.keys(entries).length);
 console.log(JSON.stringify({native,ms,...row}));
}
