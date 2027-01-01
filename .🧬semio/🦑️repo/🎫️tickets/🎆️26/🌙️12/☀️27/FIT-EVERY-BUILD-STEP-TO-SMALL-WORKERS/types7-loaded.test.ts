import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {loadedFiles,noVerdict,sameText} from "./types7-loaded.ts";

/** 🧪️ A tiny live tree and a copy in which `value.ts` is an own file, reached by its relative path and by a package name whose link leads to live until own-packages.py gives the copy its own link. */
const box=mkdtempSync(join(tmpdir(),"types7-loaded-")),live=join(box,"live"),copy=join(box,"copy"),cache=join(box,"cache");
afterAll(()=>rmSync(box,{recursive:true,force:true}));
const write=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
for(const root of [live,copy]){
 write(join(root,"pkg/Value.ts"),"export class Value{#own=1;read(){return this.#own;}}\n");
 write(join(root,"use/a.ts"),'import {Value} from "@semio-tech/value/Value.ts";\nimport {Value as Near} from "../pkg/Value.ts";\nexport const same:Near=new Value();\n');
}
write(join(live,"alone.ts"),"export const alone=1;\n");
write(join(live,"node_modules/other/index.d.ts"),"export {};\n");
mkdirSync(join(live,"node_modules/@semio-tech"),{recursive:true});symlinkSync(join(live,"pkg"),join(live,"node_modules/@semio-tech/value"));symlinkSync(join(live,"node_modules"),join(copy,"node_modules"));
const record=(...files:string[]):void=>{rmSync(cache,{recursive:true,force:true});mkdirSync(join(cache,"p"),{recursive:true});write(join(cache,"p/x.tsbuildinfo"),JSON.stringify({fileNames:files.map(file=>relative(realpathSync(join(cache,"p")),realpathSync(file)))}));};
const load=()=>record(join(copy,"use/a.ts"),join(copy,"pkg/Value.ts"),join(copy,"node_modules/@semio-tech/value/Value.ts"),join(copy,"node_modules/other/index.d.ts"));

test("a file reached by its path in the copy and by a package name on live is seen twice, and there is no verdict",()=>{
 load();
 const read=loadedFiles(cache,copy,live,["use/a.ts"]);
 expect([read.loaded,[...read.fromLive],[...read.twice],[...read.missed],read.unknown]).toEqual([4,["pkg/value.ts"],["pkg/value.ts"],[],0]);
 expect(noVerdict(read,1)).toContain("seen twice");
 expect(noVerdict(loadedFiles(cache,copy,live,["pkg/Value.ts"]),1)).toContain("live's text of pkg/value.ts");
});

test("a file only live gives is counted and allows a verdict; an unknown name, no record or no list does not",()=>{
 record(join(copy,"use/a.ts"),join(live,"alone.ts"));
 const read=loadedFiles(cache,copy,live,["use/a.ts"]);
 expect([[...read.fromLive],read.twice.size,noVerdict(read,1)]).toEqual([["alone.ts"],0,undefined]);
 expect(noVerdict(read,0)).toContain("list of the changed files");
 write(join(cache,"p/x.tsbuildinfo"),JSON.stringify({fileNames:["../../nowhere.ts"]}));
 expect(noVerdict(loadedFiles(cache,copy,live,["use/a.ts"]),1)).toContain("could not be found");
 rmSync(join(cache,"p"),{recursive:true});
 expect(noVerdict(loadedFiles(cache,copy,live,["use/a.ts"]),1)).toContain("no build record");
});

test("the compiler's own library files, named without a folder, are not unknown; the same name with a folder is",()=>{
 record(join(copy,"use/a.ts"));
 const at=join(cache,"p/x.tsbuildinfo"),own=(JSON.parse(readFileSync(at,"utf8")) as {fileNames:string[]}).fileNames;
 write(at,JSON.stringify({fileNames:["lib.d.ts","lib.es5.d.ts","lib.es2015.symbol.wellknown.d.ts",...own]}));
 const read=loadedFiles(cache,copy,live,["use/a.ts"]);
 expect([read.loaded,read.builtIn,read.unknown,noVerdict(read,1)]).toEqual([4,3,0,undefined]);
 write(at,JSON.stringify({fileNames:["./lib.es5.d.ts","other.d.ts","lib.ts",...own]}));
 expect(loadedFiles(cache,copy,live,["use/a.ts"]).unknown).toBe(3);
});

test("an error reads the same from two folders: paths and the place of the cut do not count, everything else does",()=>{
 const text=(path:string)=>`Property 'held' does not exist on type 'typeof import("${path}...'.`;
 expect(sameText(text("/live/a/b"))).toBe(sameText(text("/a/much/longer/copy/a")));
 expect(sameText(`Type 'import("/live/a/b").Value' is not assignable to type 'number'.`)).toBe(sameText(`Type 'import("/copy/a/b").Value' is not assignable to type 'number'.`));
 expect(sameText(`Type 'import("/live/a").Value' is not assignable to type 'number'.`)).not.toBe(sameText(`Type 'import("/live/a").Value' is not assignable to type 'string'.`));
 expect(sameText(text("/live/a"))).not.toBe(sameText(text("/live/a").replace("held","other")));
 expect(sameText("Type 'string' is not assignable to type 'number'.")).toBe("Type 'string' is not assignable to type 'number'.");
});

test("with the copy's own package links the file is seen once",()=>{
 const run=spawnSync("python3",["-I","-c","import sys;sys.path.insert(0,sys.argv[1]);import importlib.util as u;s=u.spec_from_file_location('o',sys.argv[1]+'/own-packages.py');m=u.module_from_spec(s);s.loader.exec_module(m);print(m.own(sys.argv[2],sys.argv[3]))",import.meta.dir,copy,live],{encoding:"utf8"});
 expect([run.status,run.stdout.trim()]).toEqual([0,"1"]);
 load();
 const read=loadedFiles(cache,copy,live,["pkg/Value.ts"]);
 expect([read.fromLive.size,read.twice.size,noVerdict(read,1)]).toEqual([0,0,undefined]);
});

test("one side cut inside the path, the other whole: the same error; more words behind the path stay another one",()=>{
 const whole="Property 'q' does not exist on type 'typeof import(\"/a/b/c.ts\")'.",cut="Property 'q' does not exist on type 'typeof import(\"/long/er/a/b...'.";
 expect(sameText(cut)).toBe(sameText(whole));
 expect(sameText(whole.replace("'q'","'r'"))).not.toBe(sameText(cut));
 expect(sameText("Type 'import(\"/a/b/c.ts\").X' is not assignable.")).not.toBe(sameText("Type 'import(\"/a/b/c.ts\").Y' is not assignable."));
});
