import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {compilerTemporaryArgumentsV1,compilerTemporaryUnitDirectoryV1} from "../../🧵️lane/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import envelope from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️path-envelope/🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};

const here=fileURLToPath(new URL(".",import.meta.url)),rustc=process.env.SEMIO_TEST_RUSTC??"rustc";
const objects=(directory:string)=>readdirSync(directory).filter(name=>name.endsWith(".rcgu.o")).sort();
const digest=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
const compile=(root:string,unit:string,source:string,temporaries:readonly string[])=>{
 const out=join(root,unit,"out");mkdirSync(out,{recursive:true});writeFileSync(join(root,unit,"lib.rs"),source);
 const args=["--crate-name",corpus.crate,"--crate-type","lib","--emit=link","-C","metadata=deadbeef","-C","extra-filename="+corpus.extraFilename,"-C","codegen-units=2","-C","save-temps","-Z","threads=1","--out-dir",out,join(root,unit,"lib.rs")];
 const run=spawnSync(rustc,[...temporaries,...args],{encoding:"utf8",env:{...process.env,RUSTC_BOOTSTRAP:"1"}});
 expect(run.status,run.stderr).toBe(0);return out;
};

test("every output directory has its own fixed-width temporary directory, the same one on every call, and an independent hash agrees with the corpus",()=>{
 const names=corpus.cases.map(row=>basename(compilerTemporaryUnitDirectoryV1("/lane/z",row.outDirectory)));
 expect(names).toEqual(corpus.cases.map(row=>row.directory));
 expect(names.every(name=>name.length===UNIT_CACHE_POLICY_V1.layout.compilerTemporaryUnitCharacters&&/^[0-9a-f]+$/u.test(name))).toBe(true);
 expect(new Set(names).size).toBe(names.length);
 expect(compilerTemporaryUnitDirectoryV1("/lane/z",corpus.cases[0]!.outDirectory)).toBe(compilerTemporaryUnitDirectoryV1("/lane/z",corpus.cases[0]!.outDirectory));
 const oracle=spawnSync(testPythonV1()??"python3",["-I",join(here,"🐍️.py")],{input:JSON.stringify(corpus),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(names);
});

test("the path envelope and the unit cache agree on the width of the unit directory",()=>{
 expect(envelope.definitions.Policy.const.temporaryUnitCharacters).toBe(UNIT_CACHE_POLICY_V1.layout.compilerTemporaryUnitCharacters);
 expect(envelope.definitions.Policy.const.temporaryDirectory).toBe(UNIT_CACHE_POLICY_V1.layout.compilerTemporaries);
});

test.skipIf(spawnSync(rustc,["-vV"]).status!==0)("two units of one crate with the same canonical metadata and file-name suffix keep their own codegen objects when they compile into one lane, and rustc itself shows that one shared directory would mix them",()=>{
 const root=mkdtempSync(join(tmpdir(),"unit-temporaries-")),lane=join(root,"z"),source=(value:number)=>`pub fn f()->u32{${value}}\npub fn g()->u32{${value+1}}\n`;
 try{
  const first=join(root,"a","out"),second=join(root,"b","out"),flags=["--crate-name",corpus.crate,"--out-dir"];
  const one=compilerTemporaryArgumentsV1(lane,[...flags,first,"-Z","threads=1"],first),two=compilerTemporaryArgumentsV1(lane,[...flags,second,"-Z","threads=1"],second);
  expect(one).not.toEqual(two);
  compile(root,"a",source(1),one);const kept=join(one[1]!.slice("temps-dir=".length));const before=objects(kept).map(name=>digest(join(kept,name)));
  compile(root,"b",source(7),two);
  expect(objects(kept).map(name=>digest(join(kept,name)))).toEqual(before);
  expect(objects(two[1]!.slice("temps-dir=".length)).length).toBe(before.length);
  expect(dirname(kept)).toBe(lane);
  const shared=join(root,"shared");mkdirSync(shared);const flat=["-Z","temps-dir="+shared];
  compile(root,"a",source(1),flat);const alone=objects(shared).map(name=>digest(join(shared,name)));
  compile(root,"b",source(7),flat);
  expect(objects(shared).map(name=>digest(join(shared,name)))).not.toEqual(alone);
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);
