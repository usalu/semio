/** 🩹️ A `TMPDIR` that is gone (a retired cache image) must not make every `mktemp` of the bootstrap fail (`Node.js provisioning failed` in the dependencies stage of a worker whose collector retired its temporary image): the function drops it so the system default takes over, and leaves a usable one alone. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";

const script=readFileSync(join(import.meta.dirname,"..","..","🐚️.sh"),"utf8"),body=/repair_temporary_directory\(\) \{[\s\S]*?\n\}\n/u.exec(script)?.[0],log="log() { :; }\n";

const run=(value:string|undefined)=>spawnSync("bash",["-c",`${log}${body}\nrepair_temporary_directory; d="$(mktemp -d)" && rmdir "$d" && printf '%s' "\${TMPDIR-unset}"`],{encoding:"utf8",env:{PATH:process.env.PATH??"",...value===undefined?{}:{TMPDIR:value}}});

test("a missing or unwritable TMPDIR is dropped so mktemp works again and a usable one is kept",()=>{
  expect(body).toBeDefined();
  const box=mkdtempSync(join(tmpdir(),"bootstrap-tmp-")),usable=join(box,"tmp");mkdirSync(usable);
  try{
    expect(run(join(box,"retired"))).toMatchObject({status:0,stdout:"unset"});
    expect(run(usable)).toMatchObject({status:0,stdout:usable});
    expect(run(undefined)).toMatchObject({status:0,stdout:"unset"});
  }finally{rmSync(box,{recursive:true,force:true});}
});
