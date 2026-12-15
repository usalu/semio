import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {auditDirModesV1,dirModeFindingsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧬️vectors.json" with {type:"json"};

const here=import.meta.dir;

test("the findings of the vectors are counted and sampled as the vectors say",()=>{
 for(const row of vectors.cases)expect(dirModeFindingsV1(row.rows)).toEqual({count:row.count,sample:row.sample});
});

test("an independent python oracle gives the same findings for every vector",()=>{
 const policy=join(mkdtempSync(join(tmpdir(),"dir-modes-")),"policy.json");
 writeFileSync(policy,JSON.stringify(schema.definitions.DirModesPolicy.const));
 const run=spawnSync("python3",["-I",join(here,"..","🐍️.py"),join(here,"..","🧬️vectors.json"),policy],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(vectors.cases.map(row=>({count:row.count,sample:row.sample})));
});

test("a worktree with a directory that lost its search bit reports it; the skipped names are not entered",async()=>{
 const root=mkdtempSync(join(tmpdir(),"dir-modes-"));
 try{
  mkdirSync(join(root,"good"));mkdirSync(join(root,"bad"));mkdirSync(join(root,"node_modules","deep"),{recursive:true});
  chmodSync(join(root,"node_modules","deep"),0o666);chmodSync(join(root,"bad"),0o666);
  expect(await auditDirModesV1(root)).toEqual({count:1,sample:["bad"]});
 }finally{chmodSync(join(root,"bad"),0o755);chmodSync(join(root,"node_modules","deep"),0o755);rmSync(root,{recursive:true,force:true});}
});

test("both languages word the finding",()=>{
 const {en,de}=schema.definitions.Texts.const;
 expect(en.dirModes).toContain("{count}");expect(de.dirModes).toContain("{count}");expect(de.dirModes).not.toBe(en.dirModes);
});
