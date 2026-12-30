/** ✋️ The bootstrap writer asks the hold of the compaction before it sweeps the `._*` files of the store, and writes its archive either way; Python's `tarfile` reads the archive. Scratch store and scratch repository only.
 * @see ../🟦️.ts `writeBootstrapArchiveV1` */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {storePathsV1} from "../../../📒️journal/🟦️.ts";
import {COMPACTION_HOLD_PATH_V1} from "../../../🗜️compaction/✋️hold/🟦️.ts";
import {seedV1,type ReplicaEventV1} from "../../🟦️.ts";
import {writeBootstrapArchiveV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/✋️held-litter.json";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`held-litter-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const git=(worktree:string,...args:readonly string[]):void=>{const ran=spawnSync("git",["-C",worktree,"-c","user.name=t","-c","user.email=t@t","-c","commit.gpgsign=false","-c","core.hooksPath=/dev/null",...args],{encoding:"utf8"});if(ran.status!==0)throw new Error(ran.stderr);};
const put=(file:string,text:string):string=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);return file;};
const members=(archive:string):string[]=>{const ran=spawnSync("python3",["-I","-c","import sys,tarfile;print(chr(10).join(tarfile.open(sys.argv[1]).getnames()))",archive],{encoding:"utf8"});if(ran.status!==0)throw new Error(ran.stderr);return ran.stdout.trim().split("\n");};

for(const item of fixture.cases)test(item.name,async()=>{
 const store=temp("store"),worktree=temp("tree"),options={worktree,storeRoot:store,originId:"g1-server",groupId:"g1"},events:ReplicaEventV1[]=[];
 put(join(worktree,"a.txt"),"hello\n");
 git(worktree,"init","-q");git(worktree,"add","-A");git(worktree,"commit","-qm","seed");
 await seedV1(options);
 if(item.switch!==null)put(join(worktree,...COMPACTION_HOLD_PATH_V1.split("/")),item.switch);
 const paths=storePathsV1(store),litter=[put(join(paths.heads,"._g1-server_head.json"),"x"),put(join(paths.root,"bootstrap","code","d","._sealed.json"),"x")];
 put(join(paths.root,"bootstrap","code","d","sealed.json"),"x");
 const written=await writeBootstrapArchiveV1({...options,now:()=>Date.now()+90*60_000},undefined,event=>{events.push(event);});
 expect([written.outcome,members(written.archive).includes("a.txt")]).toEqual(["built",true]);
 expect(litter.map(file=>existsSync(file))).toEqual([item.kept,item.kept]);
 const lines=events.filter(event=>event.reason==="compaction-held");
 expect(lines.length).toBe(item.kept?1:0);
 for(const line of lines)expect(line.message).toContain(" / ");
},60_000);
