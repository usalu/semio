import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync,statSync} from "node:fs";
import {dirname,join,posix} from "node:path";
import list from "../../🔣️.json" with {type:"json"};
import reviewed from "../🧫️reviewed.json" with {type:"json"};

const root=join(import.meta.dirname,"../".repeat(12)),build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const statics=/^[ \t]*(?:import|export)\b(?![ \t]+type\b)(?:[^;'"]*?\bfrom[ \t]*)?[ \t]*["'](\.{1,2}\/[^"']+)["']/gmu,lazy=/(?<!typeof )(?<![.\w])import\([ \t]*["'](\.{1,2}\/[^"']+)["'][ \t]*[,)]/gu;
const held=(path:string):boolean=>{try{return statSync(join(root,path)).isFile();}catch{return false;}};
const imported=(file:string):string[]=>{
 const text=readFileSync(join(root,file),"utf8").split("\n").filter(line=>!/^\s*(?:\*|\/\/|\/\*\*)/u.test(line)).join("\n");
 return [...text.matchAll(statics),...text.matchAll(lazy)].map(match=>posix.join(dirname(file),match[1]!));
};

test("what the lock files and their entry import is in the list or reviewed, and the reviewed names stay few",()=>{
 const outside=[...new Set(list.walked.flatMap(imported))].filter(file=>file.startsWith(build)&&/\.(?:ts|tsx|mjs|js)$/u.test(file)&&held(file)&&!list.folders.some(folder=>file.startsWith(folder))).map(file=>file.slice(build.length)).sort();
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"🐍️.py"),root],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect((JSON.parse(run.stdout) as string[]).sort()).toEqual(outside);
 expect({unreviewed:outside.filter(file=>!reviewed.files.includes(file)),gone:reviewed.files.filter(file=>!outside.includes(file))}).toEqual({unreviewed:[],gone:[]});
 expect(reviewed.files.length).toBeLessThanOrEqual(25);
});
