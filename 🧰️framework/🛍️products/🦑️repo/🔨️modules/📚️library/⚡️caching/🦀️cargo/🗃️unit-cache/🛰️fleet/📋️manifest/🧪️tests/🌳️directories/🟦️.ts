import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {treeSourcesV1,unitSourcesV1} from "../../../../🔏️key/🔗️sources/🟦️.ts";
import {foldManifestV1,manifestCoversV1,manifestDirectoriesV1,manifestOfV1,manifestUnionV1,manifestWithinBoundsV1,observedManifestV1,readManifestV1,writeManifestV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

/** 🌳️ Contract of the directories of an input manifest: more than 512 files fold into directories by one deterministic rule (fixed by the vectors beside this file and recomputed by the Python oracle, also over seeded cases), a directory is keyed as one tree digest equal to the oracle's, a file below a listed directory is covered, and the manifest survives its own storage unchanged. */
const scratch:string[]=[],sha=(text:string|Uint8Array)=>createHash("sha256").update(text).digest("hex");
const directory=(label:string)=>{const path=realpathSync(mkdtempSync(join(tmpdir(),`tree-${label}-`)));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const python=testPythonV1(),oracle=(request:unknown):any=>{
 const run=Bun.spawnSync([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify(request)),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode,run.stderr.toString()).toBe(0);return JSON.parse(run.stdout.toString());
};
const expand=(groups:readonly {pattern:string;count:number}[])=>groups.flatMap(group=>Array.from({length:group.count},(_,index)=>group.pattern.replace("{i}",String(index))));

test("the vectors fix what folds: the directory with the most files first, ties by the smaller name, a climb over single-file directories, no fold of a root token, a listed directory swallows what lies below it",()=>{
 const folded=vectors.cases.map(row=>foldManifestV1(expand(row.groups),row.directories));
 vectors.cases.forEach((row,index)=>{expect(folded[index]!.directories,row.name).toEqual(row.expected.directories);expect(folded[index]!.files.length,row.name).toBe(row.expected.fileCount);});
 expect(manifestWithinBoundsV1(manifestOfV1(expand(vectors.cases[1]!.groups),[]))).toBe(true);
 expect(manifestWithinBoundsV1(manifestOfV1(expand(vectors.cases[4]!.groups),[])),"files that cannot fold stay over the bound").toBe(false);
 expect(manifestOfV1(expand(vectors.cases[4]!.groups),[]).files.length).toBe(vectors.maximumFiles+1);
 for(const row of folded)expect(foldManifestV1(row.files,row.directories),"folding is idempotent").toEqual(row);
});

test.skipIf(!python)("the fold equals the independent Python model over the vectors and 120 seeded manifests",()=>{
 const fixed=vectors.cases.map(row=>({files:expand(row.groups),directories:row.directories}));
 expect(oracle({kind:"fold",cases:fixed})).toEqual(fixed.map(row=>foldManifestV1(row.files,row.directories)));
 const seeds=Array.from({length:120},(_,index)=>index+1),rows=oracle({kind:"generated",seeds}) as {case:{files:string[];directories:string[]};result:unknown}[];
 expect(rows.length).toBe(120);
 for(const row of rows)expect(foldManifestV1(row.case.files,row.case.directories)).toEqual(row.result as ReturnType<typeof foldManifestV1>);
 expect(rows.some(row=>(row.result as {directories:string[]}).directories.length>0),"the seeds fold something").toBe(true);
});

test("a directory is keyed as one tree digest equal to the Python model's, moved by any file, absent and empty differ, and what the compilation itself writes is no part of it",()=>{
 const base=directory("tree"),tree=join(base,"tables");
 for(const [name,text] of Object.entries(vectors.tree.files)){mkdirSync(dirname(join(tree,name)),{recursive:true});writeFileSync(join(tree,name),text);}
 const digest=(path:string)=>sha(readFileSync(path));
 const first=treeSourcesV1(tree,digest)!;expect(first.files.length).toBe(3);
 const empty=join(base,"empty");mkdirSync(empty);
 if(python)expect(oracle({kind:"tree",paths:[tree,empty,join(base,"absent")]})).toEqual([first.sha256,treeSourcesV1(empty,digest)!.sha256,treeSourcesV1(join(base,"absent"),digest)!.sha256]);
 expect(new Set([first.sha256,treeSourcesV1(empty,digest)!.sha256,treeSourcesV1(join(base,"absent"),digest)!.sha256]).size).toBe(3);
 const written=join(tree,"semio-compiler-resources","1795376000000-4242-0","observation.json");mkdirSync(dirname(written),{recursive:true});writeFileSync(written,"{}");
 expect(treeSourcesV1(tree,digest)!.sha256,"the observation file of a proc-macro is ignored").toBe(first.sha256);
 const moved=directory("moved");
 for(const [name,text] of Object.entries(vectors.tree.files)){mkdirSync(dirname(join(moved,"elsewhere",name)),{recursive:true});writeFileSync(join(moved,"elsewhere",name),text);}
 expect(treeSourcesV1(join(moved,"elsewhere"),digest)!.sha256,"the digest does not depend on where the directory lies").toBe(first.sha256);
 writeFileSync(join(tree,"sub","b.txt"),"changed");expect(treeSourcesV1(tree,digest)!.sha256).not.toBe(first.sha256);
});

test("the unit key covers every file of a listed directory: a new or changed file moves it, the same tree on another machine gives the same key, and the files below it are covered for the gap check",async()=>{
 const make=(label:string)=>{const base=directory(label);mkdirSync(join(base,"src"),{recursive:true});mkdirSync(join(base,"gen","tables"),{recursive:true});writeFileSync(join(base,"src","lib.rs"),"fn main(){}");for(let index=0;index<5;index++)writeFileSync(join(base,"gen","tables",`t${index}.json`),String(index));return base;};
 const one=make("one"),two=make("two"),digest=(path:string)=>sha(readFileSync(path));
 const keyed=async(base:string)=>unitSourcesV1(join(base,"src","lib.rs"),undefined,undefined,digest,[],[],[{name:"@@semio-ws@@/gen/tables",path:join(base,"gen","tables")}]);
 const first=(await keyed(one))!,other=(await keyed(two))!;
 expect(first.sha256,"machines with another root and the same tree agree").toBe(other.sha256);
 expect(first.rows.map(row=>row[0])).toContain("⟨tree⟩/@@semio-ws@@/gen/tables");
 expect(first.files.filter(file=>file.includes("tables")).length).toBe(5);
 writeFileSync(join(two,"gen","tables","t9.json"),"new");expect((await keyed(two))!.sha256,"a new file moves the key").not.toBe(first.sha256);
 const plain=await unitSourcesV1(join(one,"src","lib.rs"),undefined,undefined,digest);expect(plain!.sha256).not.toBe(first.sha256);
});

test("a manifest with directories covers the files and directories below them, keeps them through its storage and the union, and spells them per machine",()=>{
 const roots=[{path:"/m1",token:"@@semio-ws@@",preferred:true}] as const,home=directory("store"),id="a".repeat(64);
 const manifest=manifestOfV1(["@@semio-ws@@/gen/tables/t1.json","@@semio-ws@@/gen/other.json"],["SEMIO_X"],["@@semio-ws@@/gen/tables"]);
 expect(manifest).toEqual({files:["@@semio-ws@@/gen/other.json"],directories:["@@semio-ws@@/gen/tables"],env:["SEMIO_X"]});
 expect(manifestCoversV1(manifest,manifestOfV1(["@@semio-ws@@/gen/tables/deeper/x.json"],[]))).toBe(true);
 expect(manifestCoversV1(manifest,manifestOfV1([],[],["@@semio-ws@@/gen/tables/deeper"]))).toBe(true);
 expect(manifestCoversV1(manifest,manifestOfV1([],[],["@@semio-ws@@/gen"]))).toBe(false);
 expect(manifestCoversV1(manifest,manifestOfV1(["@@semio-ws@@/gen/tables2/x.json"],[]))).toBe(false);
 const union=manifestUnionV1(manifest,observedManifestV1(["gen/tables/new.json","gen/more.json"],{cwd:"/m1",roots}));
 expect(union.files).toEqual(["@@semio-ws@@/gen/more.json","@@semio-ws@@/gen/other.json"]);expect(union.directories).toEqual(["@@semio-ws@@/gen/tables"]);
 writeManifestV1(home,id,union,true);expect(readManifestV1(home,id)).toEqual({manifest:union,shared:true});
 expect(manifestDirectoriesV1(union,[{path:"/other/place",token:"@@semio-ws@@",preferred:true}])).toEqual([{name:"@@semio-ws@@/gen/tables",path:join("/other/place","gen","tables")}]);
 expect(manifestWithinBoundsV1(manifestOfV1([],[],Array.from({length:65},(_,index)=>`@@semio-ws@@/gen/d${index}`)))).toBe(false);
});
