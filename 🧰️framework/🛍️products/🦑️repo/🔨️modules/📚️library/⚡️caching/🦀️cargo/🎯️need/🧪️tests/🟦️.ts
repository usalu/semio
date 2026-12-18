import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {cargoCoherenceV1,cargoHeldNoticeV1,cargoNeedV1} from "../🟦️.ts";
import cases from "./🧫️fixtures/🔣️cases.json" with {type:"json"};

/** 🎯️ Contract: for every language-agnostic fixture case the need of a command and the split of the Cargo gaps of a tree into blocking and held back equals the expectation, and the verdict of real `cargo metadata --no-deps --offline` (the third-party oracle) agrees with the split: the tree without the held back members is accepted exactly when nothing blocks, and a command that reads the whole workspace is refused by Cargo exactly when a member is missing. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
function findCargo():string|undefined{
 if(process.env.SEMIO_TEST_CARGO)return process.env.SEMIO_TEST_CARGO;
 for(const root of[process.env.SEMIO_TEST_CHECKOUT,"/Users/ueli/Documents/semio"]){
  if(root===undefined)continue;
  try{
   const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1],base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains"),name=readdirSync(base).find(entry=>channel!==undefined&&entry.startsWith(channel));
   if(name!==undefined&&existsSync(join(base,name,"bin","cargo")))return join(base,name,"bin","cargo");
  }catch{}
 }
 return undefined;
}
const cargo=findCargo(),real=cargo===undefined?test.skip:test;
const make=(files:Readonly<Record<string,string>>)=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"need-")));scratch.push(root);
 for(const [path,text] of Object.entries(files)){mkdirSync(join(root,dirname(path)),{recursive:true});writeFileSync(join(root,path),text);}
 return root;
};
const oracle=(root:string)=>spawnSync(cargo!,["metadata","--no-deps","--offline","--format-version","1","--manifest-path",join(root,"Cargo.toml")],{cwd:root,encoding:"utf8",env:{...process.env,PATH:dirname(cargo!)+":"+process.env.PATH}}).status===0;
const without=(files:Readonly<Record<string,string>>,dropped:readonly string[])=>({...files,"Cargo.toml":files["Cargo.toml"]!.replace(/members = (\[.*\])/u,(_all,list:string)=>"members = "+JSON.stringify((JSON.parse(list) as string[]).filter(member=>!dropped.includes(member))))});

for(const row of cases){
 test("fixture: "+row.name,()=>{
  const root=make(row.files as unknown as Record<string,string>),need=cargoNeedV1({root,cwd:root,operation:row.operation}),found=cargoCoherenceV1(root,need);
  expect(need).toEqual(row.need as never);
  expect(found.blocking.map(gap=>gap.directory)).toEqual(row.blocking);
  expect(found.held.map(gap=>gap.directory)).toEqual(row.held);
 });
 if(row.need.kind!=="none")real("oracle: "+row.name,()=>{
  const reduced=make(without(row.files as unknown as Record<string,string>,row.held));
  expect(oracle(reduced)).toBe(row.blocking.length===0);
 },30000);
}

test("a held back member is a short notice in both languages, never empty text",()=>{
 expect(cargoHeldNoticeV1([])).toBeUndefined();
 const notice=cargoHeldNoticeV1(["a","b","c","d"].map(name=>({reason:"member" as const,manifest:"Cargo.toml",directory:"crates/"+name,detail:"crates/"+name})))!;
 expect(notice).toContain("4 Cargo workspace member(s)");expect(notice).toContain("Cargo-Workspace-Mitglied");expect(notice).toContain("crates/a, crates/b, crates/c +1");
});

test("a cargo command needs the closure its selection names, or the workspace when it names none",()=>{
 const root=make({"Cargo.toml":"[workspace]\nmembers = []\n"}),operation=["cargo","check","-p","a"];
 expect(cargoNeedV1({root,cwd:root,operation},{selection:()=>({directories:["crates/a","libs/shared"]})})).toEqual({kind:"crates",roots:["crates/a","libs/shared"]});
 expect(cargoNeedV1({root,cwd:root,operation},{selection:()=>undefined})).toEqual({kind:"workspace"});
 expect(cargoNeedV1({root,cwd:root,operation})).toEqual({kind:"workspace"});
});

test("an incomplete closure with every member present is no settle matter: the manifest gate and Cargo name it",()=>{
 const root=make({"Cargo.toml":"[workspace]\nmembers = [\"crates/d\"]\n","crates/d/Cargo.toml":"[package]\nname = \"d\"\nversion = \"0.1.0\"\n[dependencies]\nlost = { path = \"../../libs/lost\" }\n"});
 expect(cargoCoherenceV1(root,{kind:"crates",roots:["crates/d"]})).toEqual({blocking:[],held:[]});
});

test("cancellation reaches the member scan",()=>{
 const root=make({"Cargo.toml":"[workspace]\nmembers = [\"gone\"]\n"}),controller=new AbortController(),reason=Error("cancelled");controller.abort(reason);
 expect(()=>cargoCoherenceV1(root,{kind:"workspace"},controller.signal)).toThrow(reason);
});
