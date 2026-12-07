import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {bootstrapSeedArgumentsV1,replaceableBootstrapExecutableV1} from "../🟨️.mjs";
import {prepareBootstrapWorkspaceV1} from "../🔗️workspace.mjs";
import fixture from "./🔣️.json" with {type:"json"};

test("the bootstrap compiles only the fixed seed with literal argv",()=>{
 const {source,output,argv}=fixture.compiler,db=new Database(":memory:");
 try{
  const actual=bootstrapSeedArgumentsV1(source,output);
  expect(actual).toEqual(argv);
  const expected=db.query("select json_array('--edition=2024','--crate-type=bin','--crate-name','repo_seed','-Copt-level=2','-Cstrip=symbols',?1,'-o',?2) argv").get(source,output) as {argv:string};
  expect(actual).toEqual(JSON.parse(expected.argv));
 }finally{db.close();}
});

test("the pristine source namespace resolves its package and refuses foreign content",async()=>{
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!parent)throw Error("Owned seed fixture scratch directory required");
 const root=mkdtempSync(join(parent,"seed-")),row=fixture.workspace,member=join(root,row.path);
 try{
  mkdirSync(member);
  writeFileSync(join(root,"package.json"),JSON.stringify({workspaces:[row.path]}));
  writeFileSync(join(member,"package.json"),JSON.stringify({name:row.name,type:"module",exports:row.entry}));
  writeFileSync(join(member,row.entry),"export default "+JSON.stringify(row.value)+"\n");
  prepareBootstrapWorkspaceV1(root,()=>{});
  const owned=join(root,"node_modules",row.name);
  expect(realpathSync(owned)).toBe(realpathSync(member));
  const result=Bun.spawnSync([process.execPath,"-e","import value from "+JSON.stringify(row.name)+"; console.log(value)"],{cwd:root,env:process.env,stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stdout.toString().trim()).toBe(row.value);
  rmSync(owned);
  mkdirSync(owned);
  writeFileSync(join(owned,"untouched"),"retained");
  expect(()=>prepareBootstrapWorkspaceV1(root,()=>{})).toThrow("Foreign workspace package");
  expect(existsSync(join(owned,"untouched"))).toBe(true);
 }finally{rmSync(root,{recursive:true});}
});

test("bootstrap only replaces file entries owned by the installation directory",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"publication-")),bin=join(root,"bin"),db=new Database(":memory:");
 try{
  mkdirSync(join(bin,"artifacts"),{recursive:true});
  writeFileSync(join(bin,"artifacts","repo"),"previous seed");
  writeFileSync(join(root,"foreign"),"external file");
  for(const row of fixture.publication){
   const path=join(bin,row.name);
   if(row.kind==="file")writeFileSync(path,"current seed");
   if(row.kind==="directory")mkdirSync(path);
   if(row.target)symlinkSync(row.target,path,row.kind==="directory-link"?"dir":"file");
   const expected=db.query("select case when ?1 in ('missing','file') then 1 when ?1='link' and ?2='artifacts/repo' then 1 else 0 end ok").get(row.kind,row.target??"") as {ok:number};
   expect(Boolean(expected.ok)).toBe(row.replaceable);
   expect(replaceableBootstrapExecutableV1(path),row.name).toBe(row.replaceable);
  }
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
