import {readFile,writeFile,cp} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join,dirname} from "node:path";
import {fileURLToPath} from "node:url";
import {strict as assert} from "node:assert";
const ticket=dirname(fileURLToPath(import.meta.url)),gen=join(ticket,"🗑️generated"),from=join(gen,"nr3"),to=join(gen,"nr4"),r=JSON.parse(await readFile(join(gen,"cancellation-nr3-receipt.json"),"utf8"));
const hash=b=>createHash("sha256").update(b).digest("hex");
for(const [p,h] of Object.entries(r.live))assert.equal(hash(await readFile(p)),h,p);
for(const [p,h] of Object.entries(r.files)){assert(join(to,p).length<=256,p);assert.equal(hash(await readFile(join(from,p))),h,p)}
const path=Object.keys(r.files).find(p=>p.includes("🎟️turn/🧪️tests/🦀️.rs"));assert(path);let s=await readFile(join(from,path),"utf8");
const changes=[
['fn admit_scoped_probe(caller:&mut OriginalJobFixtureCaller,creation:RetainedCloneGrant)->','fn admit_scoped_probe(caller:&mut OriginalJobFixtureCaller,creation:RetainedCloneGrant,turns:RetainedCloneGrant)->'],
['retained:creation,site:"scoped-cancel-worker"','retained:turns,site:"scoped-cancel-worker"'],
['let grant=policy(&law["issued"]);let creation=policy(&law["policy"]);let stock=', 'let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:1048576,maximum_capacity_bytes:4194304,maximum_release_bytes:4194304,maximum_depth:128};let creation=policy(&law["policy"]);let stock='],
['let mut first=admit_scoped_probe(&mut caller,creation);let mut sibling=admit_scoped_probe(&mut caller,creation);','let mut first=admit_scoped_probe(&mut caller,creation,grant);let mut sibling=admit_scoped_probe(&mut caller,creation,grant);']
];
for(const [a,b] of changes){assert.equal(s.split(a).length,2,a);s=s.replace(a,b)}
await cp(from,to,{recursive:true,errorOnExist:true,force:false});const m=JSON.parse(await readFile(join(to,"stage.json"),"utf8"));assert.equal(m.id,"nr3");m.id="nr4";await writeFile(join(to,"stage.json"),JSON.stringify(m,null,2)+"\n");await writeFile(join(to,path),s);const files={...r.files,[path]:hash(Buffer.from(s))},next={...r,stage:"nr4",files};await writeFile(join(gen,"cancellation-nr4-receipt.json"),JSON.stringify(next,null,2)+"\n",{flag:"wx"});console.log(JSON.stringify({file:path,before:r.files[path],after:files[path],manifest:hash(await readFile(join(to,"stage.json"))),receipt:hash(await readFile(join(gen,"cancellation-nr4-receipt.json")))}));

