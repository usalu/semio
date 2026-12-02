import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {announceLinkedUnitV1} from "../../🟦️.ts";

/** 📣️ Contract: a unit that a peer compiled is announced to Cargo only once every output carries the name Cargo looks for. Cargo starts the dependants of a pipelined unit the moment it reads the metadata announcement, so a name that appears later (a dependant ran into `extern location ... does not exist` on a unit that finished a moment before); the TypeScript function, the fixture and an independent Python model agree.
 * @see ./🐍️.py */
const announce=(row:typeof fixture.cases[number])=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"h339-announce-")));
 try{
  for(const name of row.files)writeFileSync(join(root,name),name.endsWith(".d")?name+": a.rs\n":"bytes");
  const link=row.canonical===""?undefined:{directory:root,canonical:row.canonical,cargo:row.cargo,frame:root,cargoCwd:root},seen:string[][]=[];
  announceLinkedUnitV1(link,{stdout:row.stdout,stderr:row.stderr},(stdout,stderr)=>{seen.push([stdout,stderr,...row.namesAtAnnouncement.map(name=>existsSync(join(root,name))?"present":"missing:"+name)]);});
  return seen;
 }finally{rmSync(root,{recursive:true,force:true});}
};
test("every output carries the name Cargo looks for at the moment the announcement is written",()=>{
 for(const row of fixture.cases)expect(announce(row),row.label).toEqual([[row.stdout,row.stderr,...row.namesAtAnnouncement.map(()=>"present")]]);
});
test("the messages reach Cargo exactly once and unchanged, also when linking fails",()=>{
 const seen:string[][]=[];
 announceLinkedUnitV1({directory:join(tmpdir(),"h339-absent-"+process.pid),canonical:"-a",cargo:"-b",frame:"/",cargoCwd:"/"},{stdout:"out",stderr:"err"},(stdout,stderr)=>{seen.push([stdout,stderr]);});
 expect(seen).toEqual([["out","err"]]);
});
test("an independent Python model names the same files",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.cases.map(row=>[...row.namesAtAnnouncement].sort()));
});
test("the launcher announces an offloaded unit through that function and never writes the messages of a peer directly",()=>{
 const text=readFileSync(join(import.meta.dir,"../../../📜️script.ts"),"utf8");
 expect(text).toContain("announceLinkedUnitV1(");
 expect(text).not.toContain("process.stdout.write(remote.stdout)");
});
