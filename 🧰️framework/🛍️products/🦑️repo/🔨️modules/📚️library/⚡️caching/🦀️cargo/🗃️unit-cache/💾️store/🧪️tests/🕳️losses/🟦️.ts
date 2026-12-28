/** 🕳️ The script pruner names why it drops an entry: the shared pruning vectors and the Python oracle of the native pruner decide, and every pass that drops one leaves a record with the store and its room. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import schema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import {casObjectPathV1} from "../../../../../../🏗️build/🗄️cas/🗃️store/🟦️.ts";
import {lossCauseV1} from "../../🕳️loss/🟦️.ts";
import {pruneEntriesV1} from "../../🟦️.ts";

const native=join(import.meta.dir,"../../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧪️tests");
const vectors=JSON.parse(readFileSync(join(native,"🧫️fixtures/prune.json"),"utf8")) as {cases:{name:string;present:string[];packed?:string[];entry:unknown;why:unknown}[]};
const scratch=mkdtempSync(join(tmpdir(),"losses-")),previous=process.env.SEMIO_CAS_ROOT;
afterAll(()=>{if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;rmSync(scratch,{recursive:true,force:true});});

test("the cause of every shared vector is the fixture's and the oracle's",()=>{
 const oracle=spawnSync(process.env.SEMIO_TEST_PYTHON_BINARY??"python3",["-I",join(native,"🐍️prune.py")],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as unknown[];
 vectors.cases.forEach((row,index)=>{
  const present=new Set([...row.present,...row.packed??[]]);
  expect(lossCauseV1(row.entry,digest=>present.has(digest)),row.name).toEqual(row.why as never);
  expect(expected[index],row.name).toEqual(row.why as never);
 });
});

test("a pass records what it dropped and why, with the store and its room; a pass that drops nothing records nothing",()=>{
 const root=join(scratch,"root"),cas=join(scratch,"cas"),kept="a".repeat(64),gone="b".repeat(64);process.env.SEMIO_CAS_ROOT=cas;
 const object=casObjectPathV1(cas,kept);mkdirSync(dirname(object),{recursive:true});writeFileSync(object,"x");
 mkdirSync(join(cas,"v1"),{recursive:true});writeFileSync(join(cas,"v1","guard-collections.jsonl"),JSON.stringify({capBytes:7,reserveBytes:9})+"\n");
 const directory=join(root,"e","ab","key1");mkdirSync(directory,{recursive:true});
 writeFileSync(join(directory,"1.json"),JSON.stringify({outputs:[{sha256:kept}]}));
 pruneEntriesV1(root,Date.now());
 const log=join(root,"y","losses.jsonl");expect(existsSync(log)).toBe(false);
 writeFileSync(join(directory,"2.json"),JSON.stringify({outputs:[{sha256:gone}]}));writeFileSync(join(directory,"3.json"),"not json");
 expect(pruneEntriesV1(root,Date.now()).entries).toBe(2);
 const record=JSON.parse(readFileSync(log,"utf8").trim()) as {losses:{entry:string}[]};
 const ajv=new Ajv({strict:true});ajv.addSchema(schema);const valid=ajv.getSchema(schema.$id+"#/definitions/LossPass")!;
 expect(valid(record),JSON.stringify(valid.errors)).toBe(true);
 expect(record).toMatchObject({version:1,pruner:"script",store:cas,removed:2,capBytes:7,reserveBytes:9});
 expect([...record.losses].sort((left,right)=>left.entry<right.entry?-1:1)).toEqual([
  {entry:"e/ab/key1/2.json",cause:"missing",role:"output",digest:gone,again:false},
  {entry:"e/ab/key1/3.json",cause:"unreadable",role:null,digest:null,again:false},
 ] as never);
});
