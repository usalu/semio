import {mkdirSync,mkdtempSync,existsSync,readFileSync,readdirSync,realpathSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {homedir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import cases from "./🔣️.json" with {type:"json"};

/** 🧱️ The scratch workspace of the closed preparation tests: a repository workspace of a package that depends on others, a member beside it that may be broken or missing, a lock written by real Cargo, and the toolchain the tests run. */
export const scratch:string[]=[];
function findCargo():string|undefined{
 if(process.env.SEMIO_TEST_CARGO)return process.env.SEMIO_TEST_CARGO;
 const base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains");
 try{
  const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(fileURLToPath(new URL("../../../../../../../../../../",import.meta.url)),"rust-toolchain.toml"),"utf8"))?.[1],name=readdirSync(base).find(row=>channel!==undefined&&row.startsWith(channel));
  if(name!==undefined&&existsSync(join(base,name,"bin","cargo")))return join(base,name,"bin","cargo");
 }catch{}
 try{const name=readdirSync(base).find(row=>row.startsWith("stable"));if(name!==undefined)return join(base,name,"bin","cargo");}catch{}
 return undefined;
}
export const cargo=findCargo();
export const plain=(home:string):Record<string,string>=>({...Object.fromEntries(Object.entries(process.env).filter((row):row is [string,string]=>typeof row[1]==="string"&&!/^(RUSTC|RUSTC_WRAPPER|RUSTC_WORKSPACE_WRAPPER|RUSTFLAGS|RUSTDOC|CARGO_.*|SEMIO_.*)$/u.test(row[0]))),HOME:home,CARGO_HOME:join(homedir(),".cargo"),PATH:`${dirname(cargo??"")}:${process.env.PATH}`,RUSTC:join(dirname(cargo??""),"rustc")});
export const write=(root:string,files:Readonly<Record<string,string>>)=>{for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}};
export function fixture(broken:boolean):string{
 const root=realpathSync(mkdtempSync(join("/tmp","prepare-")));scratch.push(root,root+"-gen");
 write(root,cases.workspace);
 const made=spawnSync(cargo!,["generate-lockfile","--offline","--manifest-path",join(root,"Cargo.toml")],{cwd:root,encoding:"utf8",env:plain(join(root,".home"))});
 if(made.status!==0)throw Error(made.stderr);
 if(broken)write(root,{...cases.breakage,"Cargo.toml":cases.workspace["Cargo.toml"].replace('"libs/testkit"]','"libs/testkit","crates/missing"]')});
 return root;
}
