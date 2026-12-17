/** 🔭️ Contract: a source file that signals a process (`process.kill(`, `kill(`, `killpg`, `.kill(`) is listed in `files.txt`, the senders not yet moved behind the signal guard (`../../🚦️guard/🟦️.ts`), the recorder of [[ownedKillRecorderV1]] or `record_kill`; the list only shrinks, so a new raw sender fails here. `git grep` is the independent oracle of the scan.
 * @see ./files.txt */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

const pattern=/process\.kill\(|[^a-zA-Z_.]kill\(|killpg|\.kill\(/u,root=spawnSync("git",["rev-parse","--show-toplevel"],{encoding:"utf8"}).stdout.trim();
const tracked=spawnSync("git",["ls-files","-z","--","*.ts","*.mjs","*.rs",":!:*/🧪️tests/*",":!:*/🚦️guard/*",":!:.🧬semio/*"],{cwd:root,encoding:"utf8",maxBuffer:1<<28}).stdout.split("\0").filter(Boolean);
const listed=new Set(readFileSync(join(dirname(fileURLToPath(import.meta.url)),"files.txt"),"utf8").split("\n").filter(Boolean));

test("no source file signals a process unless it is listed as not yet recorded",()=>{
 const found=tracked.filter(file=>{try{return pattern.test(readFileSync(join(root,file),"utf8"));}catch{return false;}});
 expect(found.filter(file=>!listed.has(file))).toEqual([]);
 const oracle=spawnSync("git",["grep","-lE","process\\.kill\\(|[^a-zA-Z_.]kill\\(|killpg|\\.kill\\(","--","*.ts","*.mjs","*.rs",":!:*/🧪️tests/*",":!:*/🚦️guard/*",":!:.🧬semio/*"],{cwd:root,encoding:"utf8",maxBuffer:1<<28}).stdout.split("\n").filter(Boolean);
 expect(oracle.filter(file=>!listed.has(file))).toEqual([]);
 expect([...listed].filter(file=>!found.includes(file)),"remove migrated files from files.txt").toEqual([]);
});
