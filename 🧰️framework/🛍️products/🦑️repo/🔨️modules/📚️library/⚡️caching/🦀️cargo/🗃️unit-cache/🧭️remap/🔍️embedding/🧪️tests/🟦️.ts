import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {embeddedPathValuesV1,pathSensitiveV1} from "../🟦️.ts";

test("a path value is counted, a file that is only included is not",()=>{
 expect(embeddedPathValuesV1('const D:&str=env!("CARGO_MANIFEST_DIR");')).toBe(1);
 expect(embeddedPathValuesV1('fn d()->PathBuf{PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("x")}')).toBe(1);
 expect(embeddedPathValuesV1('const T:&str=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/../x.json"));')).toBe(0);
 expect(embeddedPathValuesV1('include!(concat!(env!("OUT_DIR"),"/gen.rs"));')).toBe(0);
 expect(embeddedPathValuesV1('include!(concat!(env!("OUT_DIR"),"/gen.rs")); const O:&str=env!("OUT_DIR");')).toBe(1);
 expect(embeddedPathValuesV1('fn f(){ let _=option_env!("CARGO_MANIFEST_DIR"); }')).toBe(1);
 expect(embeddedPathValuesV1('fn f(){ let _=env!("CARGO_PKG_NAME"); }')).toBe(0);
});
test("the scan follows modules and reports the real paths only when a file of the unit embeds one",()=>{
 const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"embedding-")));
 try{
  mkdirSync(join(base,"src"),{recursive:true});
  writeFileSync(join(base,"src","lib.rs"),"mod inner;\npub fn a()->u32{1}\n");
  writeFileSync(join(base,"src","inner.rs"),'pub fn dir()->&\'static str{env!("CARGO_MANIFEST_DIR")}\n');
  expect(pathSensitiveV1({source:join(base,"src","lib.rs"),manifest:base,cwd:base})).toEqual([base]);
  writeFileSync(join(base,"src","inner.rs"),"pub fn b()->u32{2}\n");
  expect(pathSensitiveV1({source:join(base,"src","lib.rs"),manifest:base,cwd:base})).toEqual([]);
  expect(pathSensitiveV1({source:join(base,"src","missing.rs"),manifest:base,cwd:base})).toEqual([base]);
  expect(pathSensitiveV1({source:join(base,"src"),manifest:base,cwd:base})).toEqual([base]);
 }finally{rmSync(base,{recursive:true,force:true});}
});

type CaseV1=Readonly<{name:string;files?:Readonly<Record<string,string>>;generated?:Readonly<{modules:number;embedInLast?:boolean}>;tests:boolean;sensitive:boolean;oracle?:boolean}>;
const filesOf=(row:CaseV1):Record<string,string>=>{
 const files:Record<string,string>={...row.files};
 if(row.generated){
  const count=row.generated.modules;
  files["src/lib.rs"]=Array.from({length:count},(_,index)=>`mod m${index};`).join("\n");
  for(let index=0;index<count;index++)files[`src/m${index}.rs`]=row.generated.embedInLast&&index===count-1?'#[used] static D:&str=env!("CARGO_MANIFEST_DIR");':"pub fn a()->u32{1}";
 }
 return files;
};
const write=(base:string,files:Readonly<Record<string,string>>):void=>{for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(base,path)),{recursive:true});writeFileSync(join(base,path),text);}};
const fixture=()=>(JSON.parse(readFileSync(join(import.meta.dir,"🔣️.json"),"utf8")) as {cases:readonly CaseV1[]}).cases;
test("the embedding fixture holds for every case",()=>{
 for(const row of fixture()){
  const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"embedding-fixture-")));
  try{
   write(base,filesOf(row));
   expect({name:row.name,sensitive:pathSensitiveV1({source:join(base,"src","lib.rs"),manifest:base,cwd:base,tests:row.tests}).length>0}).toEqual({name:row.name,sensitive:row.sensitive});
  }finally{rmSync(base,{recursive:true,force:true});}
 }
});

const channel=(()=>{for(const root of [process.env.SEMIO_TEST_CHECKOUT,process.cwd(),"/Users/ueli/Documents/semio"]){if(root===undefined)continue;try{const value=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1];if(value!==undefined)return value;}catch{}}return undefined;})();
const compiler=(()=>{if(process.env.SEMIO_TEST_RUSTC)return process.env.SEMIO_TEST_RUSTC;try{const base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains"),name=readdirSync(base).find(entry=>channel!==undefined&&entry.startsWith(channel+"-"));return name===undefined?undefined:join(base,name,"bin","rustc");}catch{return undefined;}})();
const embedsIn=(base:string,marker:string,tests:boolean):boolean=>{
 const output=join(base,"out-"+marker);mkdirSync(output);
 const run=spawnSync(compiler!,["--edition=2021","--crate-name","oracle","--crate-type","lib",...tests?["--test"]:[],"--emit=obj","-C","opt-level=0","-C","codegen-units=1","--out-dir",output,join(base,"src","lib.rs")],{cwd:base,encoding:"utf8",env:{...process.env,RUSTC_BOOTSTRAP:"1",CARGO_MANIFEST_DIR:"/oracle-"+marker+"/manifest-directory"}});
 expect(run.status,run.stderr).toBe(0);
 return readdirSync(output).some(name=>readFileSync(join(output,name)).includes(Buffer.from("/oracle-"+marker+"/manifest-directory")));
};
(compiler!==undefined&&existsSync(compiler)?test:test.skip)("the real compiler agrees: a unit is path-sensitive exactly when its object file holds the manifest directory",()=>{
 for(const row of fixture().filter(row=>row.oracle!==false)){
  const base=realpathSync(mkdtempSync(join(realpathSync(tmpdir()),"embedding-oracle-")));
  try{
   write(base,filesOf(row));
   expect({name:row.name,compiled:embedsIn(base,"a",row.tests)}).toEqual({name:row.name,compiled:row.sensitive});
  }finally{rmSync(base,{recursive:true,force:true});}
 }
});
