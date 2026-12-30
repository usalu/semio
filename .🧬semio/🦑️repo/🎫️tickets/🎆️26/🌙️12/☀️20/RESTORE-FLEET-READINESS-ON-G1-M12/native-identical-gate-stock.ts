import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,rm,writeFile,access} from "node:fs/promises";
import {join,resolve} from "node:path";
const file=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs");
const {stageNativeV1}=await import(file);
const t=process.argv.at(-1)!;
const root=await mkdtemp(join(t,"🗑️generated","native-same-"));
try{
 const native=join(root,"native"),target=join(native,"repo"),candidate=join(root,"candidate"),ran=join(root,"ran");
 const body='#!/bin/sh\nprintf \"called\\n\" > "$MARKER"\nprintf \'{"ok":false,"error":"injected"}\\n\'\nexit 1\n';
 await mkdir(native);
 await writeFile(target,body,{mode:0o755});
 await writeFile(candidate,body,{mode:0o755});
 const result=await stageNativeV1(root,candidate,{...process.env,MARKER:ran},{gateMs:2000});
 const gate=JSON.parse(await readFile(join(native,"gate.json"),"utf8"));
 assert.equal(result.action,"current");
 assert.equal(gate.ok,true);
 assert.equal(gate.sha256,createHash("sha256").update(body).digest("hex"));
 await assert.rejects(access(ran));
 console.log(JSON.stringify({action:result.action,gateGreen:true,binaryExecuted:false}));
}finally{await rm(root,{force:true,recursive:true});}
