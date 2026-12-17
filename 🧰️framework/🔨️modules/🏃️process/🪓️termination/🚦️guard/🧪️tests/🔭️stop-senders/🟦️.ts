/** 🔭️ Contract: no source file that names a stop or continue signal also sends a process signal unless it is the signal guard itself or listed in `files.txt` (the senders not yet moved behind the guard, only a shrinking list: a new raw sender of `SIGSTOP` or `SIGCONT`, the signals that froze a worker on 2026-12-15, fails here). Files are read from the live worktree (`SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`, the sealed snapshot holds only the files a run imports), tracked or new. The Python oracle scans the same files and decides the same samples.
 * @see ../../🧬️schema/🔣️.json
 * @see ./files.txt */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const law=schema.definitions.Law.const,here=dirname(fileURLToPath(import.meta.url)),oracle=join(here,"🐍️.py"),schemaFile=join(here,"../../🧬️schema/🔣️.json");
const tokens=law.tokens.map(text=>new RegExp(text,"u")),senders=law.senders.map(text=>new RegExp(text,"u"));
const flagged=(text:string):boolean=>{const code=text.split("\n").filter(line=>!law.commentPrefixes.some(prefix=>line.trim().startsWith(prefix))).join("\n");return tokens.some(token=>token.test(code))&&senders.some(sender=>sender.test(text));};
const root=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT||spawnSync("git",["rev-parse","--show-toplevel"],{encoding:"utf8"}).stdout.trim();
const tracked=spawnSync("git",["-c","core.quotepath=off","ls-files","-z","--cached","--others","--exclude-standard","--","*.ts","*.mjs","*.rs","*.sh","*.py",":!:*/🧪️tests/*",":!:.🧬semio/*",`:!:*${law.primitive}*`],{cwd:root,encoding:"utf8",maxBuffer:1<<28}).stdout.split("\0").filter(Boolean);

test("the samples are flagged as the fixture says by both implementations",()=>{
 const samples=(JSON.parse(readFileSync(join(here,"🧫️fixtures/🔣️.json"),"utf8")) as {samples:{name:string;text:string;flagged:boolean}[]}).samples;
 for(const sample of samples)expect(flagged(sample.text),sample.name).toBe(sample.flagged);
 const run=spawnSync("python3",["-I",oracle,schemaFile,"samples",join(here,"🧫️fixtures/🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);expect(JSON.parse(run.stdout)).toEqual(samples.map(sample=>sample.flagged));
});

test("no tracked source sends a stop or continue signal outside the guard and the shrinking list",()=>{
 const listed=new Set(readFileSync(join(here,"files.txt"),"utf8").split("\n").filter(Boolean));
 const found=tracked.filter(file=>{try{return flagged(readFileSync(join(root,file),"utf8"));}catch{return false;}});
 expect(found.filter(file=>!listed.has(file))).toEqual([]);
 expect([...listed].filter(file=>!found.includes(file)),"remove migrated files from files.txt").toEqual([]);
 const run=spawnSync("python3",["-I",oracle,schemaFile,"scan"],{cwd:root,input:tracked.join("\0"),encoding:"utf8",maxBuffer:1<<28});
 expect(run.status,run.stderr).toBe(0);expect((JSON.parse(run.stdout) as string[]).sort()).toEqual([...found].sort());
});
