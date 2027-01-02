import {describe,expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {closeSync,existsSync,openSync,readFileSync,renameSync,utimesSync,writeSync} from "node:fs";
import {chmod,mkdir,mkdtemp,readdir,rm,symlink,truncate,utimes,writeFile} from "node:fs/promises";
import {execFileSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import foldTable from "../../../../../../🔨️modules/📁️filesystem/📂️paths/🔤️fold/🔣️.json" with {type:"json"};
import gitignoreOracle from "ignore";
import {absoluteUnitsV1,caseDependentIgnoresV1,compileIgnoreV1,foldNameV1,pathBudgetV1,PATH_LIMIT_UNITS_V1,gitPrivateV1,gitSharedV1,hashFileV1,linkRefusalV1,litterFilesV1,litterPathV1,litterVolumeWarningV1,LITTER_POLICY_V1,localOnlyPathV1,localOnlyRefusalV1,LOCAL_ONLY_POLICY_V1,refusePathV1,scanSharedV1,sharedV1,sweepLitterV1,type FleetPathRefusalV1} from "../🟦️.ts";

type Group={name:string;lines?:string[];source?:"repository";cases:{path:string;directory:boolean;ignored:boolean}[]};
type PathCase={path:string;times?:number;suffix?:string;refusal:FleetPathRefusalV1|null};
type LinkCase={path:string;target:string;refusal:FleetPathRefusalV1|null};
type GitCase={path:string;shared:boolean};
type FoldCase={a:string;b:string;same:boolean;note:string};

const groups=fixture.ignore as unknown as Group[],paths=fixture.paths as unknown as PathCase[],links=fixture.links as unknown as LinkCase[],gitCases=fixture.git as unknown as GitCase[],folds=fixture.folds as unknown as FoldCase[];
const posix=process.platform!=="win32";
const repositoryText=():string=>{
 let directory=import.meta.dir;
 while(!existsSync(join(directory,".gitignore"))){
  if(dirname(directory)===directory)throw Error("The repository .gitignore was not found above the tests");
  directory=dirname(directory);
 }
 return readFileSync(join(directory,".gitignore"),"utf8");
};
const textOf=(group:Group):string=>group.source==="repository"?repositoryText():(group.lines??[]).join("\n");
const pathOf=(row:PathCase):string=>row.path.repeat(row.times??1)+(row.suffix??"");

test("the fixture satisfies the closed schema",()=>{
 const ajv=new Ajv({strict:false,allowUnionTypes:true}),check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors?.[0])).toBe(true);
});

describe("gitignore vectors",()=>{
 for(const group of groups)test(group.name,()=>{
  const ignore=compileIgnoreV1(textOf(group));
  for(const row of group.cases)expect(ignore.ignores(row.path,row.directory),`${row.path} directory=${row.directory}`).toBe(row.ignored);
 });
});

test("the fold table satisfies the closed schema, is sorted, is idempotent and never lists ASCII",()=>{
 const ajv=new Ajv({strict:false,allowUnionTypes:true}),check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/FoldTable"});
 expect(check(foldTable),JSON.stringify(check.errors?.[0])).toBe(true);
 const points=foldTable.map.map(entry=>entry[0] as number);
 expect([...points].sort((left,right)=>left-right)).toEqual(points);
 for(const [point,folded] of foldTable.map as [number,string][]){
  expect(foldNameV1(String.fromCodePoint(point)),point.toString(16)).toBe(folded);
  expect(foldNameV1(folded),point.toString(16)).toBe(folded);
 }
});

describe("fold vectors",()=>{
 for(const row of folds)test(`${JSON.stringify(row.a)} and ${JSON.stringify(row.b)} are ${row.same?"one name":"two names"}: ${row.note}`,()=>{expect(foldNameV1(row.a)===foldNameV1(row.b)).toBe(row.same);});
 test("every pair that this file system stores as one name folds to one name (APFS and NTFS merge more than ext4; the fleet refuses the union)",async()=>{
  const root=await mkdtemp(join(tmpdir(),"boundary-fold-"));
  try{
   let merged=0;
   for(const row of folds){
    const directory=await mkdtemp(join(root,"p-"));
    await writeFile(join(directory,row.a),"1");await writeFile(join(directory,row.b),"2");
    if((await readdir(directory)).length===1){merged++;expect(foldNameV1(row.a),`${JSON.stringify(row.a)} ${JSON.stringify(row.b)}`).toBe(foldNameV1(row.b));}
   }
   expect(merged>0||process.platform==="linux").toBe(true);
  }finally{await rm(root,{recursive:true,force:true});}
 });
});

test("the path budget measures the real absolute path in the unit of each operating system",()=>{
 const windows=pathBudgetV1("win32"),mac=pathBudgetV1("darwin"),linux=pathBudgetV1("linux"),long=pathBudgetV1("win32",true);
 expect([windows.unit,windows.limit,long.limit,mac.unit,mac.limit,linux.limit]).toEqual(["utf16",259,32766,"utf8",1023,4095]);
 expect(PATH_LIMIT_UNITS_V1).toBe(256);
 expect(absoluteUnitsV1(windows,"C:\\semio","a/b")).toBe("C:\\semio\\a\\b".length);
 expect(absoluteUnitsV1(windows,"C:\\semio\\","\u{1F600}")).toBe(9+2);
 expect(absoluteUnitsV1(mac,"/Users/Shared/semio","\u{1F600}")).toBe(Buffer.byteLength("/Users/Shared/semio/")+4);
});

test("a rule that depends on case is reported at the level where git with core.ignorecase=true would hide a shared path",async()=>{
 const text="Backup/\n*.LOG\n/Out\n";
 expect(await caseDependentIgnoresV1(text,["backup/x.txt","Backup/y.txt","src/a.log","src/a.txt","out","Out","deep/out"])).toEqual(["backup","out","src/a.log"]);
 expect(await caseDependentIgnoresV1(text,["src/a.txt","a.TXT"])).toEqual([]);
});

test("the digest is the sha256 of the text and the verdicts do not depend on the call order",()=>{
 expect(compileIgnoreV1("").digest).toBe(createHash("sha256").update("").digest("hex"));
 expect(compileIgnoreV1("a\n").digest).not.toBe(compileIgnoreV1("a\r\n").digest);
 const group=groups.find(row=>row.source==="repository")!,ignore=compileIgnoreV1(textOf(group)),reversed=[...group.cases].reverse();
 for(const row of [...group.cases,...reversed,...group.cases])expect(ignore.ignores(row.path,row.directory),row.path).toBe(row.ignored);
});

test("a carriage return line ending and a trailing slash on the queried path change nothing",()=>{
 const ignore=compileIgnoreV1("build/\r\n*.log\r\n");
 expect(ignore.ignores("x/build",true)).toBe(true);
 expect(ignore.ignores("x/build/",true)).toBe(true);
 expect(ignore.ignores("a.log",false)).toBe(true);
 expect(ignore.ignores("a.txt",false)).toBe(false);
});

test("the matcher handles the whole repository file and stays fast on many paths",()=>{
 const ignore=compileIgnoreV1(repositoryText()),started=performance.now();
 let ignored=0;
 for(let i=0;i<20000;i++)if(ignore.ignores(`dir${i%97}/sub${i%13}/file${i}.ts`,false))ignored++;
 expect(ignored).toBe(0);
 expect(performance.now()-started).toBeLessThan(5000);
});

describe("path policy vectors",()=>{
 test("refusePathV1",()=>{for(const row of paths)expect(refusePathV1(pathOf(row))??null,JSON.stringify(row.path)).toBe(row.refusal);});
 test("linkRefusalV1",()=>{for(const row of links)expect(linkRefusalV1(row.path,row.target)??null,`${row.path} -> ${row.target}`).toBe(row.refusal);});
});

test("the root .git is shared by allow-list only",()=>{
 const ignore=compileIgnoreV1("");
 for(const row of gitCases){
  expect(gitSharedV1(row.path),row.path).toBe(row.shared);
  expect(sharedV1(row.path,false,ignore),row.path).toBe(row.shared&&!row.path.includes("/.git/"));
  expect(gitPrivateV1(row.path)).toBe(!row.shared&&(row.path===".git"||row.path.startsWith(".git/")));
 }
});

test("sharedV1 combines ignore, .git and the path policy",()=>{
 const ignore=compileIgnoreV1("*.log\n");
 expect(sharedV1("src/a.ts",false,ignore)).toBe(true);
 expect(sharedV1("src/a.log",false,ignore)).toBe(false);
 expect(sharedV1(".git/config",false,ignore)).toBe(false);
 expect(sharedV1(".git/index",false,ignore)).toBe(false);
 expect(sharedV1(".git/refs/heads/main",false,ignore)).toBe(true);
 expect(sharedV1(".git/index.lock",false,ignore)).toBe(false);
 expect(sharedV1(".git/info/exclude",false,ignore)).toBe(false);
 expect(sharedV1("sub/.git/config",false,ignore)).toBe(false);
 expect(sharedV1("src/con.ts",false,ignore)).toBe(false);
 expect(sharedV1(".gitignore",false,ignore)).toBe(true);
});

for(const scenario of ["stable","replaced","modified","cancelled"] as const)test(`checked source hashing is bounded when the file is ${scenario}`,async()=>{
 const root=await mkdtemp(join(tmpdir(),"boundary-mutable-")),file=join(root,"source"),replacement=join(root,"replacement");
 const {bytes,chunkBytes,checkBytes,firstByte,sha256}=fixture.mutableHash;
 const time=new Date("2020-01-01T00:00:00.000Z"),report:number[]=[],cancel=new AbortController(),reason=new Error("cancel source hash");
 const create=async(path:string)=>{
  await writeFile(path,Buffer.from([firstByte]));
  await truncate(path,bytes);
  await utimes(path,time,time);
 };
 try{
  await create(file);
  if(scenario==="replaced")await create(replacement);
  const hashing=hashFileV1(file,{signal:cancel.signal,progress(done,total){
   expect(total).toBe(bytes);
   expect(done-(report.at(-1)??0)).toBeLessThanOrEqual(chunkBytes);
   report.push(done);
   if(report.length!==1)return;
   if(scenario==="cancelled")cancel.abort(reason);
   if(scenario==="replaced")renameSync(replacement,file);
   if(scenario==="modified"){
    const handle=openSync(file,"r+");
    try{writeSync(handle,Buffer.from([1]),0,1,bytes-1);}finally{closeSync(handle);}
    utimesSync(file,time,time);
   }
  }});
  if(scenario==="stable"){
   const oracle=new Bun.CryptoHasher("sha256").update(readFileSync(file)).digest("hex");
   expect(oracle).toBe(sha256);
   expect(await hashing).toEqual({stable:true,sha256:oracle,bytes});
   expect(report).toEqual(Array.from({length:Math.ceil(bytes/chunkBytes)},(_,i)=>Math.min(bytes,(i+1)*chunkBytes)));
  }else if(scenario==="cancelled"){
   await expect(hashing).rejects.toBe(reason);
   expect(report).toEqual([chunkBytes]);
  }else{
   expect(await hashing).toEqual({stable:false});
   expect(report.at(-1)).toBe(checkBytes);
  }
 }finally{await rm(root,{recursive:true,force:true});}
});

test("hashFileV1 streams sha256 and reports a stable file",async()=>{
 const directory=await mkdtemp(join(tmpdir(),"boundary-hash-")),file=join(directory,"f.txt");
 try{
  await writeFile(file,"hello");
  expect(await hashFileV1(file)).toEqual({sha256:"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",bytes:5,stable:true});
  await writeFile(file,"");
  expect((await hashFileV1(file)).sha256).toBe("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
 }finally{await rm(directory,{recursive:true,force:true});}
});

describe("scanner",()=>{
 const withTree=async(build:(root:string)=>Promise<void>,run:(root:string)=>Promise<void>):Promise<void>=>{
  const root=await mkdtemp(join(tmpdir(),"boundary-scan-"));
  try{await build(root);await run(root);}finally{
   for(const locked of ["node_modules",".git"])await chmod(join(root,locked),0o755).catch(()=>undefined);
   await rm(root,{recursive:true,force:true});
  }
 };
 const put=async(root:string,relative:string,content="x",mode?:number):Promise<void>=>{
  await mkdir(dirname(join(root,relative)),{recursive:true});
  await writeFile(join(root,relative),content);
  if(mode!==undefined)await chmod(join(root,relative),mode);
 };

 test("lists shared files sorted with forward slashes and skips ignored trees and nested repositories whole",async()=>{
  const ignore=compileIgnoreV1("node_modules\n*.log\n/out/\n");
  await withTree(async root=>{
   await put(root,"b.txt");await put(root,"a.txt","abc");await put(root,"src/z.ts");await put(root,"src/deep/y.ts");
   await put(root,"keep.log");await put(root,"out/o.txt");await put(root,"sub/out/o.txt");await put(root,"sub/kept.txt");
   await put(root,"node_modules/x/index.js");await put(root,".git/HEAD");await put(root,".git/config");await put(root,".git/index");await put(root,".git/logs/HEAD");await put(root,"sub/.git/config");
   await put(root,"run.sh","#!/bin/sh\n",0o755);
  },async root=>{
   const scan=await scanSharedV1(root,ignore);
   expect(scan.entries.map(entry=>entry.path)).toEqual([".git/HEAD","a.txt","b.txt","run.sh","src/deep/y.ts","src/z.ts"]);
   expect(scan.refused).toEqual([]);
   const a=scan.entries.find(entry=>entry.path==="a.txt")!;
   expect(a.kind).toBe("file");expect(a.bytes).toBe(3);expect(a.mtimeMs).toBeGreaterThan(0);
   expect(scan.entries.find(entry=>entry.path==="run.sh")!.executable).toBe(posix);
   expect(scan.entries.find(entry=>entry.path==="b.txt")!.executable).toBe(false);
  });
 });

 test("hands entries to a visitor without keeping them, decides children without walking ancestors, and refuses only the leaf",async()=>{
  const ignore=compileIgnoreV1("node_modules\n*.log\n/out/\n");
  await withTree(async root=>{
   for(let index=0;index<40;index++)await put(root,`d${index%5}/e${index%3}/f${index}.txt`);
   await put(root,"d0/keep.log");await put(root,"out/o.txt");await put(root,"d1/bad:name.txt");await put(root,"d2/Same.txt");await put(root,"d2/same.txt");
  },async root=>{
   const kept=await scanSharedV1(root,ignore),seen:string[]=[],visited=await scanSharedV1(root,ignore,undefined,entry=>{seen.push(entry.path);});
   expect(visited.entries).toEqual([]);
   expect(seen.sort()).toEqual(kept.entries.map(entry=>entry.path));
   expect(visited.refused).toEqual(kept.refused);
   expect(kept.refused.map(item=>item.reason).sort()).toContain("illegal-character");
   expect(ignore.child!("d0/keep.log",false)).toBe(true);expect(ignore.child!("d0/keep.txt",false)).toBe(false);expect(ignore.child!("out",true)).toBe(true);expect(ignore.child!("sub/out",true)).toBe(false);
  });
 });

 test.skipIf(!posix||process.getuid?.()===0)("never descends into an ignored directory or a nested .git",async()=>{
  const ignore=compileIgnoreV1("node_modules\n");
  await withTree(async root=>{
   await put(root,"a.txt");await put(root,"node_modules/x.js");await put(root,".git/HEAD");await put(root,".git/config");await put(root,"sub/.git/config");
   await chmod(join(root,"node_modules"),0o000);
  },async root=>{expect((await scanSharedV1(root,ignore)).entries.map(entry=>entry.path)).toEqual([".git/HEAD","a.txt"]);});
 });

 test.skipIf(!posix)("reports safe links, refuses unsafe ones and never follows a link to a directory",async()=>{
  const ignore=compileIgnoreV1("");
  await withTree(async root=>{
   await put(root,"a.txt");await put(root,"src/b.ts");
   await symlink("a.txt",join(root,"ok"));
   await symlink("../outside",join(root,"escape"));
   await symlink("/etc/passwd",join(root,"absolute"));
   await symlink("src",join(root,"dirlink"));
  },async root=>{
   const scan=await scanSharedV1(root,ignore);
   expect(scan.entries.map(entry=>entry.path)).toEqual(["a.txt","dirlink","ok","src/b.ts"]);
   const ok=scan.entries.find(entry=>entry.path==="ok")!;
   expect(ok.kind).toBe("link");expect(ok.target).toBe("a.txt");expect(ok.executable).toBe(false);
   expect(scan.entries.find(entry=>entry.path==="dirlink")!.target).toBe("src");
   expect(scan.refused).toEqual([{path:"absolute",reason:"unsafe-link"},{path:"escape",reason:"unsafe-link"}]);
  });
 });

 test.skipIf(!posix)("refuses policy violations and does not descend into a refused directory",async()=>{
  const ignore=compileIgnoreV1("");
  await withTree(async root=>{
   await put(root,"ok.txt");await put(root,"bad:name.txt");await put(root,"trail.");await put(root,"aux.txt");await put(root,"con/inner.txt");
  },async root=>{
   const scan=await scanSharedV1(root,ignore);
   expect(scan.entries.map(entry=>entry.path)).toEqual(["ok.txt"]);
   expect(scan.refused).toEqual([{path:"aux.txt",reason:"reserved-name"},{path:"bad:name.txt",reason:"illegal-character"},{path:"con",reason:"reserved-name"},{path:"trail.",reason:"trailing-dot-or-space"}]);
  });
 });

 test("refuses the later of two names that differ only by case, the first in sorted order wins",async()=>{
  const ignore=compileIgnoreV1("");
  await withTree(async root=>{await put(root,"Case.txt","upper");await put(root,"case.txt","lower");await put(root,"other.txt");},async root=>{
   const present=await readdir(root);
   const scan=await scanSharedV1(root,ignore);
   if(present.includes("Case.txt")&&present.includes("case.txt")){
    expect(scan.entries.map(entry=>entry.path)).toEqual(["Case.txt","other.txt"]);
    expect(scan.refused).toEqual([{path:"case.txt",reason:"case-collision"}]);
   }else expect(scan.refused).toEqual([]);
  });
 });

 test("an ignored sibling does not collide with a shared one",async()=>{
  const ignore=compileIgnoreV1("Data.txt\n");
  await withTree(async root=>{await put(root,"Data.txt");await put(root,"data.txt");},async root=>{
   const scan=await scanSharedV1(root,ignore);
   expect(scan.refused).toEqual([]);
   expect(scan.entries.map(entry=>entry.path)).toEqual((await readdir(root)).includes("data.txt")?["data.txt"]:[]);
  });
 });

 test("honours an aborted signal and a missing worktree",async()=>{
  const ignore=compileIgnoreV1(""),controller=new AbortController();
  await withTree(async root=>{await put(root,"a.txt");},async root=>{
   controller.abort();
   await expect(scanSharedV1(root,ignore,controller.signal)).rejects.toBeDefined();
   await expect(scanSharedV1(join(root,"missing"),ignore)).rejects.toBeDefined();
  });
 });

 test("the output is deterministic across runs",async()=>{
  const ignore=compileIgnoreV1("*.log\n");
  await withTree(async root=>{for(let i=0;i<40;i++)await put(root,`d${i%5}/f${i}.txt`);},async root=>{
   const first=await scanSharedV1(root,ignore),second=await scanSharedV1(root,ignore);
   expect(second).toEqual(first);
   expect(first.entries.map(entry=>entry.path)).toEqual(first.entries.map(entry=>entry.path).sort());
   await utimes(join(root,"d0/f0.txt"),new Date(1000),new Date(1000));
   expect((await scanSharedV1(root,ignore)).entries.find(entry=>entry.path==="d0/f0.txt")!.mtimeMs).toBe(1000);
  });
 });
});

describe("Windows behaviour, simulated on any host",()=>{
 const asWindows=async<T>(run:()=>Promise<T>):Promise<T>=>{
  const original=Object.getOwnPropertyDescriptor(process,"platform")!;
  Object.defineProperty(process,"platform",{value:"win32",configurable:true});
  try{return await run();}finally{Object.defineProperty(process,"platform",original);}
 };
 const inTree=async(build:(root:string)=>Promise<void>,run:(root:string)=>Promise<void>):Promise<void>=>{
  const root=await mkdtemp(join(tmpdir(),"boundary-win-"));
  try{await build(root);await run(root);}finally{await rm(root,{recursive:true,force:true});}
 };

 test.skipIf(!posix)("the executable bit is never reported on Windows, where the mode carries no such bit",async()=>{
  await inTree(async root=>{await writeFile(join(root,"run.sh"),"#!/bin/sh\n");await chmod(join(root,"run.sh"),0o755);},async root=>{
   expect((await scanSharedV1(root,compileIgnoreV1(""))).entries[0]!.executable).toBe(true);
   expect((await asWindows(()=>scanSharedV1(root,compileIgnoreV1("")))).entries[0]!.executable).toBe(false);
  });
 });

 test.skipIf(!posix)("a link target with backslashes is reported with forward slashes on Windows only, so the stored target and the scanned target agree",async()=>{
  await inTree(async root=>{await symlink("sub\\inner\\x.txt",join(root,"link"));},async root=>{
   expect((await scanSharedV1(root,compileIgnoreV1(""))).entries[0]!.target).toBe("sub\\inner\\x.txt");
   const windows=await asWindows(()=>scanSharedV1(root,compileIgnoreV1("")));
   expect(windows.entries[0]!.target).toBe("sub/inner/x.txt");
   expect(windows.refused).toEqual([]);
  });
 });

 test.skipIf(!posix)("a link whose target is drive-qualified or a UNC path is refused whatever the host",async()=>{
  await inTree(async root=>{await symlink("C:\\Windows",join(root,"drive"));await symlink("\\\\host\\share\\x",join(root,"unc"));await symlink("..\\up",join(root,"up"));},async root=>{
   for(const scan of[await scanSharedV1(root,compileIgnoreV1("")),await asWindows(()=>scanSharedV1(root,compileIgnoreV1("")))]){
    expect(scan.entries).toEqual([]);
    expect(scan.refused).toEqual([{path:"drive",reason:"unsafe-link"},{path:"unc",reason:"unsafe-link"},{path:"up",reason:"unsafe-link"}]);
   }
  });
 });

 test("names that differ only by case, by the final sigma or by sharp s fold to one name, different names do not",()=>{
  for(const [left,right] of[["Case.txt","case.txt"],["ας.txt","ασ.txt"],["Σ.txt","ς.txt"],["Straße","STRASSE"],["É.md","é.md"]])expect(foldNameV1(left),`${left} ${right}`).toBe(foldNameV1(right));
  for(const [left,right] of[["a.txt","b.txt"],["a.txt","a.txt "],["i","İ"],["ab","a b"]])expect(foldNameV1(left),`${left} ${right}`).not.toBe(foldNameV1(right));
 });

 test("device names are refused with superscript digits, any extension and any case, and the component beside them is not",()=>{
  for(const name of["COM\u00b9","com\u00b2.txt","Lpt\u00b3.tar.gz","NUL.","aux","Con .txt"])expect(refusePathV1(`dir/${name}`),name).toBeDefined();
  for(const name of["COM\u2074","COM10","console","nul-device","aux_1"])expect(refusePathV1(`dir/${name}`),name).toBeUndefined();
 });

 test.skipIf(!posix||process.getuid?.()===0)("hashFileV1 rejects with the original errno of an unreadable or missing file, so that the caller can tell a file held by someone else from a vanished one",async()=>{
  await inTree(async root=>{await writeFile(join(root,"locked"),"x");await chmod(join(root,"locked"),0o000);},async root=>{
   const code=async(file:string):Promise<string|undefined>=>hashFileV1(join(root,file)).then(()=>undefined,error=>(error as {code?:string}).code);
   expect(await code("locked")).toBe("EACCES");
   expect(await code("missing")).toBe("ENOENT");
   await chmod(join(root,"locked"),0o644);
  });
 });
});


describe("local-only paths never leave the machine",()=>{
 type LocalCase={path:string;localOnly:boolean;note:string};
 const rows=fixture.localOnly as unknown as LocalCase[];
 test("localOnlyPathV1 follows the language-agnostic vectors",()=>{for(const row of rows)expect(localOnlyPathV1(row.path),`${row.path}: ${row.note}`).toBe(row.localOnly);});
 test("the third-party gitignore matcher agrees on every named folder",()=>{
  const oracle=gitignoreOracle().add(LOCAL_ONLY_POLICY_V1.names.flatMap(name=>[name,name.replaceAll("\uFE0F","")])).add(LOCAL_ONLY_POLICY_V1.rooted);
  for(const row of rows.filter(row=>row.path!==".cache/fx/a"&&!row.path.startsWith(".cache/b")))expect(oracle.ignores(row.path),row.path).toBe(row.localOnly);
 });
 test("sharedV1 refuses a local-only path even when the root .gitignore does not name it",()=>{
  const ignore=compileIgnoreV1("");
  for(const row of rows)if(row.localOnly)expect(sharedV1(row.path,false,ignore),row.path).toBe(false);
  expect(sharedV1("src/a.ts",false,ignore)).toBe(true);
 });
 test("the scan publishes nothing below a local-only folder of either spelling",async()=>{
  const root=await mkdtemp(join(tmpdir(),"local-only-"));
  try{
   for(const file of["t/🗑️generated/a.log","t/🗑generated/b.log","t/keep.txt"]){await mkdir(dirname(join(root,file)),{recursive:true});await writeFile(join(root,file),"x");}
   expect((await scanSharedV1(root,compileIgnoreV1(""))).entries.map(entry=>entry.path)).toEqual(["t/keep.txt"]);
  }finally{await rm(root,{recursive:true,force:true});}
 });
 test("the refusal text is bilingual and names actor, path and owner",()=>{
  const text=localOnlyRefusalV1("replica","t/🗑️generated");
  for(const part of["replica","t/🗑️generated",LOCAL_ONLY_POLICY_V1.owner,"Refused","Abgelehnt"])expect(text).toContain(part);
 });
});

describe("operating-system litter never leaves the machine and is swept",()=>{
 type LitterCase={path:string;litter:boolean;note:string};
 const rows=fixture.litter as unknown as LitterCase[];
 test("the fixture and the policy validate against the schema",()=>{
  const ajv=new Ajv({strict:false});
  expect(ajv.validate({definitions:schema.definitions,$ref:"#/definitions/Fixture"},fixture)).toBe(true);
 });
 test("litterPathV1 follows the language-agnostic vectors",()=>{for(const row of rows)expect(litterPathV1(row.path),`${row.path}: ${row.note}`).toBe(row.litter);});
 test("the third-party gitignore matcher agrees",()=>{
  const oracle=gitignoreOracle().add([...LITTER_POLICY_V1.names,...LITTER_POLICY_V1.prefixes.map(prefix=>prefix+"*")]);
  for(const row of rows)expect(oracle.ignores(row.path),row.path).toBe(row.litter);
 });
 test("sharedV1 refuses litter even when the root .gitignore does not name it",()=>{
  const ignore=compileIgnoreV1("");
  for(const row of rows)if(row.litter)expect(sharedV1(row.path,false,ignore),row.path).toBe(false);
  expect(sharedV1("src/a.ts",false,ignore)).toBe(true);
 });
 test("the scan publishes no litter and refuses nothing for it",async()=>{
  const root=await mkdtemp(join(tmpdir(),"litter-"));
  try{
   for(const file of["a/._b.ts","a/b.ts","._top","x/.DS_Store","._dir/f"]){await mkdir(dirname(join(root,file)),{recursive:true});await writeFile(join(root,file),"x");}
   const scan=await scanSharedV1(root,compileIgnoreV1(""));
   expect(scan.entries.map(entry=>entry.path)).toEqual(["a/b.ts"]);
   expect(scan.refused).toEqual([]);
  }finally{await rm(root,{recursive:true,force:true});}
 });
 test("the sweep removes exactly the litter, files and directories, and keeps the rest and .git",async()=>{
  const root=await mkdtemp(join(tmpdir(),"litter-"));
  try{
   for(const file of["a/._b.ts","a/b.ts","._top","x/.DS_Store","._dir/f",".git/._config","keep/._not-swept-in-git/.DS_Store"]){await mkdir(dirname(join(root,file)),{recursive:true});await writeFile(join(root,file),"x");}
   expect(await litterFilesV1(root)).toEqual(["._dir","._top","a/._b.ts","keep/._not-swept-in-git","x/.DS_Store"]);
   expect(await sweepLitterV1(root)).toEqual(["._dir","._top","a/._b.ts","keep/._not-swept-in-git","x/.DS_Store"]);
   expect(await litterFilesV1(root)).toEqual([]);
   expect(existsSync(join(root,"a/b.ts"))).toBe(true);
   expect(existsSync(join(root,".git/._config"))).toBe(true);
  }finally{await rm(root,{recursive:true,force:true});}
 });
 test("the volume warning is bilingual and silent for native-attribute file systems",()=>{
  for(const volume of["apfs","ext4","ntfs","","APFS"])expect(litterVolumeWarningV1("/w",volume)).toBeUndefined();
  const text=litterVolumeWarningV1("/w","exfat")!;
  for(const part of["/w","exfat","APFS","verschieben"])expect(text).toContain(part);
  expect(litterVolumeWarningV1("/w","msdos","en")).not.toContain("verschieben");
 });
});

describe("the path law over the checked-in tree and its snapshot roots",()=>{
 const repository=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,".git"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
 const tracked=existsSync(join(repository,".git"))?execFileSync("git",["ls-files","-z"],{cwd:repository,maxBuffer:1<<28}).toString("utf8").split("\0").filter(Boolean):[];
 test("no checked-in path exceeds the fleet limit in UTF-16 units",()=>{
  const over=tracked.filter(path=>path.length>PATH_LIMIT_UNITS_V1);
  expect(over.slice(0,5)).toEqual([]);
 });
 test("the longest checked-in path fits below every snapshot root of the platform budgets",()=>{
  const longest=tracked.reduce((best,path)=>path.length>best.length?path:best,"a");
  const roots={darwin:"/Users/"+"u".repeat(16)+"/.l/0000/s/repo-99",linux:"/home/"+"u".repeat(16)+"/.l/0000/s/repo-99",win32:"C:\\Users\\"+"u".repeat(16)+"\\.l\\0000\\s\\repo-99"};
  for(const [platform,root] of Object.entries(roots)){
   const budget=pathBudgetV1(platform as NodeJS.Platform,true);
   expect(absoluteUnitsV1(budget,root,longest),platform).toBeLessThanOrEqual(budget.limit);
  }
 });
});
