import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {linkCargoNamesV1} from "../../🟦️.ts";

/** 🔗️ Contract: linking a unit under the names Cargo looks for never touches a temporary of a peer that links the same unit (a stale wrapper of a failed pass beside the restarted one, a twin): a shared temporary name let one linker delete the file the other was about to rename, so the name Cargo looks for stayed missing (`extern location ... does not exist`); the TypeScript function, the fixture and an independent Python model agree.
 * @see ./🐍️.py */
const run=(row:typeof fixture.cases[number])=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"lane-link-names-")));
 try{
  for(const name of row.files)writeFileSync(join(root,name),name.endsWith(".d")?name+": a.rs\n":"bytes");
  for(const name of row.peerTemporaries)writeFileSync(join(root,name),"peer");
  const written=linkCargoNamesV1({directory:root,canonical:row.canonical,cargo:row.cargo,frame:root,cargoCwd:root}).map(path=>path.slice(root.length+1)).sort();
  const names=readdirSync(root);
  return{written,linked:names.filter(name=>row.linked.includes(name)).sort(),peers:row.peerTemporaries.map(name=>names.includes(name)?readFileSync(join(root,name),"utf8"):"gone"),leftovers:names.filter(name=>name.endsWith(".tmp")&&!row.peerTemporaries.includes(name))};
 }finally{rmSync(root,{recursive:true,force:true});}
};
test("every output is named, a peer's temporary stays untouched and none of its own stays behind",()=>{
 for(const row of fixture.cases)expect(run(row),row.label).toEqual({written:[...row.linked].sort(),linked:[...row.linked].sort(),peers:row.peerTemporaries.map(()=>"peer"),leftovers:[]});
});
test("an independent Python model names the same files",()=>{
 const model=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 expect(JSON.parse(model.stdout)).toEqual(fixture.cases.map(row=>[...row.linked].sort()));
});
test("linking the same unit a second time leaves no temporary behind (a rename between two links of one file keeps the source)",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"lane-link-twice-")));
 try{
  writeFileSync(join(root,"libc-aa.rlib"),"bytes");
  const input={directory:root,canonical:"-aa",cargo:"-bb",frame:root,cargoCwd:root};
  linkCargoNamesV1(input);linkCargoNamesV1(input);
  expect(readdirSync(root).sort()).toEqual(["libc-aa.rlib","libc-bb.rlib"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
