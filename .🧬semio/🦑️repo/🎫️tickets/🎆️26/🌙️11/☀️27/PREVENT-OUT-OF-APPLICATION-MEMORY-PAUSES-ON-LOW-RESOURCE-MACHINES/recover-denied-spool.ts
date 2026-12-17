import {execFileSync} from "node:child_process";
import {closeSync, fstatSync, openSync, readSync} from "node:fs";
import {join, resolve} from "node:path";
import {strict as assert} from "node:assert";
import {readSpoolRegistryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📮️registry/🟦️.ts";
import {readFleetSettingsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📡️client/🟦️.ts";
import {drainUploadsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts";
import {denyGateV1, gateSignatureV1, readGateV1, writeGateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🚧️gate/🟦️.ts";

const root=resolve(process.argv[2]??"");
const pid=Number(process.argv[3]);
assert.equal(root,resolve(".cache/b/r/m/u"));
assert.ok(Number.isSafeInteger(pid)&&pid>1);
const owner=()=>execFileSync("/bin/ps",["-p",String(pid),"-o","lstart=","-o","command="],{encoding:"utf8"}).trim();
const identity=owner();
assert.ok(identity.includes("/sealed/")&&identity.endsWith(`--semio-unit-cache fleet-upload --root ${root}`));
const registration=readSpoolRegistryV1(process.env).find(row=>row.registration.root===root)?.registration;
assert.ok(registration);
const environment={...process.env,...registration.environment};
const settings=readFleetSettingsV1(root,environment);
assert.ok(settings&&settings.upload&&settings.identity===registration.identity);
const log=openSync(join(root,"x","uploader.jsonl"),"r");
let recent:string;
try{
 const size=fstatSync(log).size,bytes=Buffer.alloc(Math.min(size,262144));
 const read=readSync(log,bytes,0,bytes.length,size-bytes.length);
 recent=bytes.subarray(0,read).toString("utf8");
}finally{closeSync(log);}
const now=Date.now();
assert.ok(recent.split("\n").some(line=>{
 try{const row=JSON.parse(line);return row.pid===pid&&row.kind==="remote-skip"&&row.reason==="upload-deferred: denied"&&row.atMs>now-60000;}
 catch{return false;}
}),"A current denial from the exact retired owner is required");

const signature=gateSignatureV1(root,environment,settings.identity);
writeGateV1(root,denyGateV1(readGateV1(root),"denied",now,signature));
assert.equal(owner(),identity);
process.kill(pid,"SIGTERM");
const stop=AbortSignal.timeout(20000);
while(!stop.aborted){
 const done=await drainUploadsV1(root,environment,{idleMilliseconds:0,signal:stop});
 if(done!=="busy"){console.log(JSON.stringify(done));process.exit(0);}
 await new Promise(resolve=>setTimeout(resolve,250));
}
throw Error("The uploader lock is still owned");
