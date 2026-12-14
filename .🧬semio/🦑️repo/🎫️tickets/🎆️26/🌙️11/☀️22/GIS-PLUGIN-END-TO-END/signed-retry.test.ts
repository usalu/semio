import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,mkdirSync,rmSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {Database} from "bun:sqlite";
const lib=fileURLToPath(new URL("./signed-retry-lib.sh",import.meta.url));
const run=(fn:string,...args:string[])=>spawnSync("bash",["-c",'source "$1"; shift; "$@"',"test",lib,fn,...args],{encoding:"utf8"});
test("retry validates exact pins and never substitutes another cut",()=>{
 const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
 mkdirSync(generated,{recursive:true});
 const db=new Database(":memory:"),a="a".repeat(64),b="b".repeat(64),dir=mkdtempSync(join(generated,"retry-test-"));
 try{mkdirSync(join(dir,a.slice(0,12)));for(const digest of [a,b,"",a.toUpperCase(),a.slice(1)]){const oracle=db.query("select length(?)=64 and ? not glob '*[^0-9a-f]*'").values(digest,digest)[0]![0]===1;expect(run("signed_digest_valid",digest).status===0).toBe(oracle);const found=run("signed_find_cut",digest,dir);expect(found.status===0).toBe(digest===a);if(digest===a)expect(found.stdout.trim()).toBe(join(dir,a.slice(0,12)));}expect(run("signed_accept_digest",a,a).status).toBe(0);expect(run("signed_accept_digest",a,b).status).not.toBe(0);expect(run("signed_accept_digest","",b).stdout.trim()).toBe(b);}finally{db.close();rmSync(dir,{recursive:true,force:true});}
});
test("retry accepts only its own attempt announcement",()=>{const a="a".repeat(64),b="b".repeat(64);expect(run("signed_attempt_digest","old "+a+"\ncut "+b+"\n").stdout.trim()).toBe(b);expect(run("signed_attempt_digest","cut "+a+"\ncut "+b+"\n").status).not.toBe(0);expect(run("signed_attempt_digest","cut "+a.slice(1)+"\n").status).not.toBe(0);});

test("relauncher refuses invalid or missing pinned cut before starting repo",()=>{const script=fileURLToPath(new URL("./relaunch-signed-hub.sh",import.meta.url));for(const digest of ["","bad","f".repeat(64)]){const result=spawnSync("bash",[script],{encoding:"utf8",env:{...process.env,REUSE_DIGEST:digest}});expect(result.status).not.toBe(0);expect(result.stderr).toContain("Invalid or unavailable retained digest");}});
