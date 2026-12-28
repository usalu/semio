import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import vectors from "./🔣️.json" with {type:"json"};
import {frameDepInfoV1,neutralFrameV1} from "../../🟦️.ts";

/** 🫙️ Contract: a unit whose recorded names are relative is compiled in an empty directory with absolute paths, so no recorded name of a dependency finds a file on any machine.
 * @see ../../../🧪️tests/🙈️unreadable-source/🟦️.ts */
const exists=(path:string)=>vectors.existing.includes(path);
const frames=vectors.frames.map(row=>({label:row.label,value:neutralFrameV1({args:row.args,cwd:row.cwd,source:row.source,directory:vectors.directory},exists)?.args??null}));
const files=vectors.dependencyFiles.map(row=>({label:row.label,value:frameDepInfoV1(row.text,row.frame,row.output)}));
test("every vector gives the recorded command line and dependency file",()=>{
 vectors.frames.forEach((row,index)=>{expect(frames[index]!.value as unknown,row.label).toEqual(row.expected);});
 vectors.dependencyFiles.forEach((row,index)=>{expect(files[index]!.value,row.label).toBe(row.expected);});
});
test("an independent Python model gives the same rows",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(run.stdout.trim().split("\n").map(line=>JSON.parse(line))).toEqual(JSON.parse(JSON.stringify([...frames,...files])));
});
