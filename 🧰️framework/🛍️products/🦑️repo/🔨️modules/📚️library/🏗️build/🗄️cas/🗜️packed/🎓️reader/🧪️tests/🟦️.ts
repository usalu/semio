/** 🎓️ A writer stores an object packed only when the installed native binary declares that it reads packed objects: the shared vectors and the Python oracle decide, and both writers of the store obey. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {casReaderReadsPackedV1} from "../🟦️.ts";
import {putCasFileSyncV1} from "../../../🗃️store/🔁️sync/🟦️.ts";
import {casObjectPathV1} from "../../../🗃️store/🟦️.ts";
import layout from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const scratch=mkdtempSync(join(tmpdir(),"cas-reader-")),previous=process.env.SEMIO_REPO_INSTALL_HOME;
afterAll(()=>{if(previous===undefined)delete process.env.SEMIO_REPO_INSTALL_HOME;else process.env.SEMIO_REPO_INSTALL_HOME=previous;rmSync(scratch,{recursive:true,force:true});});

const installed=(name:string,row:typeof fixture.cases[number]):string=>{
 const home=join(scratch,name),root=join(home,...layout.unixReceiptDirectory);mkdirSync(root,{recursive:true});
 if(row.current!==null)writeFileSync(join(root,"current.json"),row.current);
 for(const[generation,text] of Object.entries(row.declarations)){mkdirSync(join(root,"g",generation),{recursive:true});writeFileSync(join(root,"g",generation,"store-formats.json"),text as string);}
 return home;
};

test("every vector has the verdict of the fixture and of the oracle",()=>{
 const oracle=spawnSync(process.env.SEMIO_TEST_PYTHON_BINARY??"python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(fixture.cases.map(row=>row.packs));
 fixture.cases.forEach((row,index)=>expect({name:row.name,packs:casReaderReadsPackedV1({SEMIO_REPO_INSTALL_HOME:installed("v"+index,row)},"linux")}).toEqual({name:row.name,packs:row.packs}));
});

test("a file written from another volume is plain for an old generation and packed for a new one",()=>{
 const source=join(scratch,"source.bin");writeFileSync(source,Buffer.alloc(1<<20,7));
 const hash=createHash("sha256").update(Buffer.alloc(1<<20,7)).digest("hex");
 for(const[label,row] of[["old",fixture.cases[1]!],["new",fixture.cases[0]!]] as const){
  process.env.SEMIO_REPO_INSTALL_HOME=installed("w-"+label,row);
  const root=join(scratch,"cas-"+label);
  expect(putCasFileSyncV1(root,source,undefined,()=>false)).toEqual({hash,size:1<<20});
  const raw=casObjectPathV1(root,hash);
  expect({label,plain:existsSync(raw),packed:existsSync(raw+".z")}).toEqual({label,plain:label==="old",packed:label==="new"});
 }
});
