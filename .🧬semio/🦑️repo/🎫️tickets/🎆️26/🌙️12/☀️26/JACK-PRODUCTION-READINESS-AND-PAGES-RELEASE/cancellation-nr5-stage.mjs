import {readFile,writeFile,cp} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join,dirname} from "node:path";
import {fileURLToPath} from "node:url";
import {strict as assert} from "node:assert";
const t=dirname(fileURLToPath(import.meta.url)),g=join(t,"🗑️generated"),from=join(g,"nr4"),to=join(g,"nr5"),r=JSON.parse(await readFile(join(g,"cancellation-nr4-receipt.json"),"utf8")),hash=b=>createHash("sha256").update(b).digest("hex");
for(const [p,h] of Object.entries(r.live))assert.equal(hash(await readFile(p)),h,p);
for(const [p,h] of Object.entries(r.files)){assert(join(to,p).length<=256,p);assert.equal(hash(await readFile(join(from,p))),h,p)}
const path=Object.keys(r.files).find(p=>p.includes("🎟️turn/🧪️tests/🦀️.rs"));let s=await readFile(join(from,path),"utf8");
const a="cx.with_original_effect(grant,|_,effect|owner.close_step(effect))",b="cx.with_original_effect(grant,|same,effect|if owner.is_original_alias_witness(same.original_cancel_token()){owner.return_alias_step(same.original_cancel_token(),effect)}else{owner.close_step(effect)})";
assert.equal(s.split(a).length,2);s=s.replace(a,b);
await cp(from,to,{recursive:true,errorOnExist:true,force:false});const m=JSON.parse(await readFile(join(to,"stage.json"),"utf8"));assert.equal(m.id,"nr4");m.id="nr5";await writeFile(join(to,"stage.json"),JSON.stringify(m,null,2)+"\n");await writeFile(join(to,path),s);const files={...r.files,[path]:hash(Buffer.from(s))},next={...r,stage:"nr5",files};await writeFile(join(g,"cancellation-nr5-receipt.json"),JSON.stringify(next,null,2)+"\n",{flag:"wx"});console.log(JSON.stringify({before:r.files[path],after:files[path],manifest:hash(await readFile(join(to,"stage.json"))),receipt:hash(await readFile(join(g,"cancellation-nr5-receipt.json")))}));

