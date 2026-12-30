/** 🧪️ `lane-drop-norm.ts` on a made-up lane: the dry run removes nothing, --go removes exactly the crate folders of one norm, a busy lane is refused; `find` is the independent oracle of what is left. */
import{expect,test}from"bun:test";
import{execFileSync,spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join,relative}from"node:path";

const units=["build/semio-s-artifact-norm-en1996/aa/fingerprint/f","build/semio-s-artifact-norm-en1996/aa/out/o.rlib","build/semio-s-artifact-norm-en1996-diff/bb/out/o","incremental/semio_s_artifact_norm_en1996_diff-3k2j/s/dep",
 "build/semio-s-artifact-norm-en199/cc/out/o","build/semio-s-artifact-norm-en19961/cc/out/o","build/semio-s-artifact-norm-en1991-diff/dd/out/o","build/semio-s-artifact-norm-contract/ee/out/o","build/semio-s-plugin-norm-ndp-en1996/ff/out/o","build/serde/gg/out/o","incremental/serde-9x/s/dep"];
const own=units.slice(0,4);

test("only the crate folders of the named norm leave, whole, and only with --go on an idle lane",()=>{
 const scratch=realpathSync(mkdtempSync(join(tmpdir(),"lane-drop-"))),root=join(scratch,"m","u"),base=join(root,"l","p1a2b3c");
 try{
  for(const unit of units){const path=join(base,"debug",unit);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"x".repeat(8192));}
  mkdirSync(join(root,"locks"),{recursive:true});
  const run=(...flags:string[])=>{const ran=spawnSync(process.execPath,[join(import.meta.dir,"lane-drop-norm.ts"),"p1a2b3c","en1996",`--root=${root}`,...flags],{encoding:"utf8"});if(!ran.stdout.trim())throw Error("no report, status "+ran.status+": "+ran.stderr.slice(-1500));return{status:ran.status,out:JSON.parse(ran.stdout.trim().split("\n").at(-1)??"null"),error:ran.stderr};};
  const files=()=>execFileSync("find",[join(base,"debug"),"-type","f"],{encoding:"utf8"}).trim().split("\n").map(path=>relative(join(base,"debug"),path)).sort();
  const dry=run();
  expect(dry.status,dry.error).toBe(0);expect(dry.out).toMatchObject({removed:false,crates:2,folders:3,keptNormNames:["semio-s-artifact-norm-contract","semio-s-artifact-norm-en19961","semio-s-plugin-norm-ndp-en1996"]});
  expect(dry.out.entries).toBe(execFileSync("find",[...["build/semio-s-artifact-norm-en1996","build/semio-s-artifact-norm-en1996-diff","incremental/semio_s_artifact_norm_en1996_diff-3k2j"].map(path=>join(base,"debug",path))],{encoding:"utf8"}).trim().split("\n").length);
  expect(files()).toEqual([...units].sort());
  mkdirSync(join(base,"v"),{recursive:true});writeFileSync(join(base,"v","unreadable-marker"),"{}");
  const held=run("--go");
  expect(held.status).toBe(3);expect(held.out).toMatchObject({removed:false,refused:"a build is in the lane"});expect(files()).toEqual([...units].sort());
  rmSync(join(base,"v"),{recursive:true});
  const done=run("--go");
  expect(done.status,done.error).toBe(0);expect(done.out).toMatchObject({removed:true,folders:3});
  expect(files()).toEqual(units.filter(unit=>!own.includes(unit)).sort());
 }finally{rmSync(scratch,{recursive:true,force:true});}
});
