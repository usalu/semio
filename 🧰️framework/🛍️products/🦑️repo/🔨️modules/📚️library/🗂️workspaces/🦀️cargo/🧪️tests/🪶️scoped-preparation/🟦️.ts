/** 🪶️ Contract: the preparation of one selected workspace reads only the closure of the packages it builds. A dependency owner that is not selected is bound through the single member the closure reaches, never through a listing of its whole roster, so a plugin workspace that depends on three framework crates does not walk the hundreds of members of the repository workspace; the reached package set is the transitive path-dependency closure an independent Python model and Cargo's own `metadata` name.
 * @see ../../🟦️.ts `prepareCargoOwners`
 * @see https://doc.rust-lang.org/cargo/commands/cargo-metadata.html */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,writeFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {cargoWorkspaceForManifest,prepareCargoOwners} from "../../🟦️.ts";
import type {CargoPhysicalObservationsV1} from "../../🛠️preparation/👁️witness/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Layout={groups:number;perGroup:number;chain:number};
const layout=():Layout=>({...fixture.root,groups:Number(process.env.SEMIO_SCOPED_PREPARATION_GROUPS)||fixture.root.groups});
const put=(root:string,path:string,body:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),body);};
const manifest=(name:string,paths:readonly string[],alias:readonly string[])=>`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n[dependencies]\n${paths.map((path,index)=>`${alias[index]}={path="${path}"}\n`).join("")}`;
function corpus(shape:Layout):string{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("SEMIO_TEST_ARTIFACT_DIR is required");mkdirSync(output,{recursive:true});
 const root=mkdtempSync(join(output,"scoped-preparation-"));
 put(root,"Cargo.toml",`[workspace]\nresolver="2"\nmembers=${JSON.stringify(Array.from({length:shape.groups*shape.perGroup},(_,at)=>`libs/${Math.floor(at/shape.perGroup)}/${at%shape.perGroup}`))}\n`);
 for(let group=0;group<shape.groups;group++)for(let index=0;index<shape.perGroup;index++){
  const directory=`libs/${group}/${index}`,uses=index%shape.chain&&index>0?[`lib-${group}-${index-1}`]:[];
  put(root,`${directory}/Cargo.toml`,manifest(`lib-${group}-${index}`,uses.map(()=>`../${index-1}`),uses));put(root,`${directory}/lib.rs`,"pub fn f(){}\n");
 }
 const nested=fixture.nested;
 put(root,`${nested.directory}/Cargo.toml`,`[workspace]\nresolver="2"\nmembers=${JSON.stringify(nested.members)}\n`);
 for(const row of nested.packages){
  const directory=`${nested.directory}/crates/${row.name}`,paths=row.uses.map(name=>{const lib=/^lib-(\d+)-(\d+)$/u.exec(name);return lib?relative(join(root,directory),join(root,`libs/${lib[1]}/${lib[2]}`)):`../${name}`;});
  put(root,`${directory}/Cargo.toml`,manifest(row.name,paths,row.uses));put(root,`${directory}/lib.rs`,"pub fn f(){}\n");
 }
 return root;
}
const oracle=(shape:Layout):Record<string,string[]>=>{
 const copy={...fixture,root:{...fixture.root,...shape}},path=join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"scoped-preparation-corpus.json");writeFileSync(path,JSON.stringify(copy));
 const result=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout);
};
const reachedNames=(result:ReturnType<typeof prepareCargoOwners>)=>[...new Set(Object.values(result.inventories).flat().map(row=>row.name))].sort();
const lists=(observations:CargoPhysicalObservationsV1,root:string)=>[...observations.values()].filter(row=>row.operation==="list"&&relative(root,row.path).startsWith("libs")).length;

test("the reached packages of every case equal the closure of the independent model",()=>{
 const shape=layout(),root=corpus(shape),expected=oracle(shape);
 for(const row of fixture.cases){
  const observations:CargoPhysicalObservationsV1=new Map(),started=performance.now(),result=prepareCargoOwners(root,cargoWorkspaceForManifest(root,row.manifest),row.names,undefined,observations),milliseconds=performance.now()-started;
  process.stderr.write("[scoped-preparation] "+JSON.stringify({case:row.id,members:shape.groups*shape.perGroup,milliseconds:Math.round(milliseconds),reached:reachedNames(result).length,listings:lists(observations,root),physical:observations.size})+"\n");
  expect([row.id,reachedNames(result)]).toEqual([row.id,expected[row.id]]);
 }
});

test("no case lists the roster of the repository workspace it only depends on",()=>{
 const shape=layout(),root=corpus(shape);
 for(const row of fixture.cases.filter(row=>row.manifest!=="Cargo.toml")){
  const observations:CargoPhysicalObservationsV1=new Map();prepareCargoOwners(root,cargoWorkspaceForManifest(root,row.manifest),row.names,undefined,observations);
  expect([row.id,lists(observations,root)]).toEqual([row.id,0]);
 }
});

const cargoPackage=(manifest:string)=>{
 const result=spawnSync(registeredToolExecutableV1("cargo"),["metadata","--no-deps","--format-version","1","--offline","--manifest-path",manifest],{encoding:"utf8",maxBuffer:1<<28});
 expect(result.status,result.stderr).toBe(0);
 return JSON.parse(result.stdout) as {packages:{name:string;manifest_path:string;dependencies:{path?:string}[]}[]};
};
test("Cargo's own manifest reading names the same closure for the whole nested workspace",()=>{
 const shape=layout(),root=corpus(shape),expected=oracle(shape)["nested-whole"]!,seen=new Map<string,string>(),todo=cargoPackage(join(root,fixture.nested.directory,"Cargo.toml")).packages.map(row=>row.manifest_path);
 while(todo.length){
  const manifest=todo.pop()!;if(seen.has(manifest))continue;
  const row=cargoPackage(manifest).packages.find(row=>realpathSync(row.manifest_path)===realpathSync(manifest))!;seen.set(manifest,row.name);
  todo.push(...row.dependencies.flatMap(dependency=>dependency.path===undefined?[]:[join(dependency.path,"Cargo.toml")]));
 }
 expect([...seen.values()].sort()).toEqual(expected);
});

test("a named package of the repository workspace is bound through the declared member, not the roster",()=>{
 const shape=layout(),root=corpus(shape),observations:CargoPhysicalObservationsV1=new Map();
 const result=prepareCargoOwners(root,cargoWorkspaceForManifest(root,"Cargo.toml"),["lib-3-3"],undefined,observations);
 expect(reachedNames(result)).toEqual(oracle(shape)["root-named"]!);
 expect(lists(observations,root)).toBe(0);
});
