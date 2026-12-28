import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {accountHomeV1,homeRootsV1} from "../../🚧️fence/🟨️.mjs";
import ledger from "../../../../🧾️ledger/🔣️policy.json";
import fixture from "./🔣️.json";

const clean=()=>Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_")&&name!=="BUN_OPTIONS"&&name!=="NODE_OPTIONS"));
function invented():string{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"home-roots-")));
 for(const file of fixture.files){mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),file);}
 for(const [link,target] of fixture.links)symlinkSync(join(root,target!),join(root,link!),"junction");
 return root;
}

test("the protected roots are the home roots of the cache ledger",()=>{
 const declared=Object.values(ledger.roots).map(root=>root.directory).filter(directory=>directory.startsWith("~/"));
 expect(declared.length).toBeGreaterThan(0);
 for(const directory of declared)expect(homeRootsV1("/invented")).toContain(join("/invented",directory.slice(2)));
});

test.skipIf(process.platform==="win32")("the home folder is the one of the account, as python pwd knows it, whatever HOME says",()=>{
 const root=invented();
 try{
  const oracle=Bun.spawnSync(["python3","-I","-c","import os,pwd;print(pwd.getpwuid(os.getuid()).pw_dir,end='')"]);
  const code=`const {accountHomeV1}=await import(${JSON.stringify(join(import.meta.dir,"../../🚧️fence/🟨️.mjs"))});process.stdout.write(accountHomeV1())`;
  const run=Bun.spawnSync([process.execPath,"-e",code],{cwd:root,env:{...clean(),HOME:root}});
  expect(run.stdout.toString(),run.stderr.toString()).toBe(oracle.stdout.toString());
  expect(accountHomeV1()).toBe(oracle.stdout.toString());
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test.skipIf(process.platform==="win32")("a test process removes and renames nothing that reaches a home root, but in its own checkout and temporary folder; its children neither",()=>{
 const root=invented(),data=join(import.meta.dir,"🔣️.json");
 try{
  const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),root,data]);
  expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
  expect(JSON.parse(oracle.stdout.toString())).toEqual(fixture.cases.map(row=>row.refused));
  const run=Bun.spawnSync([process.execPath,join(import.meta.dir,"🔬️probe.mjs"),root,data],{cwd:root,env:{...clean(),TMPDIR:join(root,fixture.temporary),BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
  expect(run.exitCode,run.stderr.toString()).toBe(0);
  const answer=JSON.parse(run.stdout.toString()) as {cases:string[];bun:{exit:number;said:string};node:{exit:number;said:string}};
  expect(answer.cases.map((verdict,index)=>[fixture.cases[index]!.call,fixture.cases[index]!.arguments[0],verdict.startsWith("A test process may not remove")?true:verdict==="done"?false:verdict])).toEqual(fixture.cases.map(row=>[row.call,row.arguments[0],row.refused]));
  expect(answer.cases[0]).toContain("Ein Testprozess darf unter den Cache-Wurzeln");
  for(const child of[answer.bun,answer.node]){expect(child.exit).not.toBe(0);expect(child.said).toContain("A test process may not remove");}
  for(const file of["account/.l/stale/file","account/.l/other/file","account/.l/3f08/pool-2/their/file","elsewhere/file"])expect(existsSync(join(root,file)),file).toBe(true);
  for(const file of["account/.l/3f08/pool-1/own","account/.l/3f08/pool-1/spare","account/.l/tmp/mine","account/notes/file","elsewhere/door"])expect(existsSync(join(root,file)),file).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
},90000);
