import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {keepWasmPackageV1,reuseWasmPackageV1,wasmInputManifestV1,wasmPackageManifestTextV1,wasmShapingArgumentsV1,type WasmRecipeV1} from "../../♻️reuse/🟦️.ts";

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const write=(root:string,files:Readonly<Record<string,string>>)=>{for(const [name,text] of Object.entries(files)){mkdirSync(dirname(join(root,name)),{recursive:true});writeFileSync(join(root,name),text);}};
const SOURCE="pub fn one() -> u8 { 1 }\n";
const recipe=(root:string,lane:string,source:string):WasmRecipeV1=>({root,sourceOwner:"engine",mode:"prototype",wasmBaseName:"engine",pkg:{name:"@semio-tech/engine",files:["engine_bg.wasm"]},threads:false,
 arguments:["--lib","--manifest-path",`${root}/engine/Cargo.toml`,"--config",`${root}/.cargo/config.toml`,"--config",`build.build-dir="${lane}"`,`--config=profile.prototype.opt-level=1`],
 environment:{CARGO_TARGET_DIR:lane,RUSTC_WRAPPER:`${lane}/wrapper`,RUSTFLAGS:"-C debuginfo=0"},commands:[["wasm-pack"],["wasm-bindgen"]],tools:{"wasm-bindgen":`${root}/../tool`},sources:[{path:`${root}/engine/src/lib.rs`,digest:sha(source)}]});

test("where a lane keeps its files is no input",()=>{
 expect(wasmShapingArgumentsV1(["--lib","--config",'build.build-dir="/a"',"--target-dir","/b",'--config=build.target-dir="/c"',"--config=profile.p.lto=\"off\""])).toEqual(["--lib",'--config=profile.p.lto="off"']);
});

test("a package built in one cut is reused in another, and one changed line builds again with the file named",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"semio-wasm-reuse-"));
 try{
  const store=join(folder,"store"),a=join(folder,"a"),b=join(folder,"b"),out=join(folder,"out"),into=join(folder,"into"),changed=SOURCE.replace("1","2");
  for(const root of [a,b])write(root,{"Cargo.lock":"version = 4\n",".cargo/config.toml":"[build]\n","engine/Cargo.toml":"[package]\n","engine/src/lib.rs":SOURCE});
  write(folder,{"tool":"bindgen 1","out/engine_bg.wasm":"wasm"});
  const built=await wasmInputManifestV1(recipe(a,join(folder,"lane-a"),SOURCE));
  await keepWasmPackageV1(store,built,new Map([["engine_bg.wasm",join(out,"engine_bg.wasm")]]),3);
  expect(await reuseWasmPackageV1(store,await wasmInputManifestV1(recipe(b,join(folder,"lane-b"),SOURCE)),into)).toMatchObject({hit:true,proven:3});
  expect(readFileSync(join(into,"engine_bg.wasm"),"utf8")).toBe("wasm");
  write(b,{"engine/src/lib.rs":changed});
  expect(await reuseWasmPackageV1(store,await wasmInputManifestV1(recipe(b,join(folder,"lane-b"),changed)),into)).toEqual({hit:false,why:"changed: engine/src/lib.rs"});
  write(folder,{"tool":"bindgen 2"});
  expect(await reuseWasmPackageV1(store,await wasmInputManifestV1(recipe(a,join(folder,"lane-a"),SOURCE)),into)).toEqual({hit:false,why:"changed: fact tool wasm-bindgen"});
 }finally{rmSync(folder,{recursive:true,force:true});}
});

test("a package whose closure runs a build script is not reused, and the package is named",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"semio-wasm-script-"));
 try{
  write(folder,{"engine/Cargo.toml":'[package]\nname = "scripted-engine"\n',"engine/build.rs":"fn main() {}\n","engine/src/lib.rs":SOURCE});
  await expect(wasmInputManifestV1(recipe(folder,join(folder,"lane"),SOURCE))).rejects.toThrow("build script of scripted-engine");
 }finally{rmSync(folder,{recursive:true,force:true});}
});

test("the package description keeps the declared fields and adds the owner and the snippets",()=>{
 const owner={version:1 as const,sourceOwner:"engine",mode:"prototype" as const};
 expect(JSON.parse(wasmPackageManifestTextV1({files:["a.js"]},owner,["snippets/x.js"]))).toEqual({type:"module",version:"0.1.0",sideEffects:["./snippets/*"],semioWasmOwner:owner,files:["a.js","snippets/x.js"]});
});
