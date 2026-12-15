import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {cargoDepInfoV1,linkCargoNameV1,linkCargoNamesV1,workspaceFrameV1} from "../../🟦️.ts";

/** 🖼️ Contract: the frame of a unit and the dependency file Cargo reads are plain functions of their input; the TypeScript functions, the fixture and an independent Python model agree.
 * @see ./🐍️.py */
const frameOf=(row:typeof fixture.frames[number])=>workspaceFrameV1({args:row.args,cwd:row.cwd,manifest:row.manifest??undefined,workspace:row.workspace??undefined,source:row.source});
test("every frame of the fixture comes out as written",()=>{for(const row of fixture.frames)expect(frameOf(row),row.label).toEqual(row.expected===null?undefined:row.expected as never);});
test("every dependency file of the fixture is spelled for Cargo as written",()=>{for(const row of fixture.depInfos)expect(cargoDepInfoV1(row.text,row),row.label).toBe(row.expected);});
test("an independent Python model gives the same frames and dependency files",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {frames:(typeof fixture.frames[number]["expected"])[];depInfos:string[]};
 expect(model.frames).toEqual(fixture.frames.map(row=>row.expected));expect(model.depInfos).toEqual(fixture.depInfos.map(row=>row.expected));
});
test("a workspace reached through a link is remapped by the directory the compiler sees, so two cuts at linked places give one set of recorded names",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"frame-link-")));
 try{
  const real=join(root,"real"),link=join(root,"link");mkdirSync(join(real,"pkg"),{recursive:true});symlinkSync(real,link);
  const oracle=spawnSync("python3",["-I","-c","import os,sys;print(os.path.realpath(sys.argv[1]))",link],{encoding:"utf8"}).stdout.trim();
  expect(oracle).toBe(real);
  const frame=workspaceFrameV1({args:["src/lib.rs","--remap-path-prefix="+join(real,"pkg")+"=."],cwd:join(real,"pkg"),manifest:join(real,"pkg"),workspace:link,source:"src/lib.rs"});
  expect(frame?.args).toEqual(["pkg/src/lib.rs","--remap-path-prefix="+oracle+"=."]);
  expect(frame?.cwd).toBe(link);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("files are linked under Cargo's names, once, with the dependency file rewritten, and a unit without a second name has nothing to link",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"h338-link-")));
 try{
  for(const name of["libx-canon.rlib","libx-canon.rlib.semio-unit","x-canon.d","other.rlib"])writeFileSync(join(root,name),name.endsWith(".d")?"x-canon.d: a.rs\n":"bytes");
  const input={directory:root,canonical:"-canon",cargo:"-cargo",frame:root,cargoCwd:root};
  expect(linkCargoNamesV1(input).map(path=>path.slice(root.length+1)).sort()).toEqual(["libx-cargo.rlib","libx-cargo.rlib.semio-unit","x-cargo.d"]);
  expect(readFileSync(join(root,"x-cargo.d"),"utf8")).toBe("x-cargo.d: a.rs\n");
  expect(readFileSync(join(root,"libx-cargo.rlib"),"utf8")).toBe("bytes");
  expect(linkCargoNamesV1(input).length,"again, in place").toBe(3);
  expect(existsSync(join(root,"other-cargo.rlib"))).toBe(false);
  expect(linkCargoNamesV1({...input,cargo:"-canon"})).toEqual([]);expect(linkCargoNamesV1({...input,cargo:""})).toEqual([]);
  expect(linkCargoNameV1(join(root,"other.rlib"),input)).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
