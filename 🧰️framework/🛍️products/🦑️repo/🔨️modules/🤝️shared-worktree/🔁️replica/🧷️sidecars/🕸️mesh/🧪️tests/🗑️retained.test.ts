/** 🗑️ The retained-partition collector owns exactly the names the opener sets aside (`birth-`, `torn-`, `-stranded-<ms>`), removes them once quiet, and never touches a live partition; Python's `re` decides the same table independently.
 * @see ../🟨️.mjs meshCollectRetainedBirthsV1
 * @see ./🧫️fixtures/🗑️retained.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshCollectRetainedBirthsV1} from "../🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🗑️retained.json" with {type:"json"};

const pattern=schema.definitions.Policy.const.disk.retainedNamePattern;

test("the declared name pattern decides every fixture row",()=>{
 expect(fixture.rows.map(row=>new RegExp(pattern,"u").test(row.name))).toEqual(fixture.rows.map(row=>row.retained));
});

test("Python re decides the fixture table like the declared pattern",()=>{
 const run=spawnSync("python3",["-I","-c","import json,re,sys;p,rows=json.load(sys.stdin);print(json.dumps([bool(re.search(p,r['name'])) for r in rows]))"],{input:JSON.stringify([pattern,fixture.rows]),encoding:"utf8"});
 expect(run.status).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.rows.map(row=>row.retained));
});

test("quiet retained partitions are removed and live partitions stay",()=>{
 const root=mkdtempSync(join(tmpdir(),"mesh-retained-")),directory=mkdtempSync(join(tmpdir(),"mesh-retained-log-")),old=new Date(Date.now()-86_400_000);
 for(const row of fixture.rows){const path=join(root,row.name);mkdirSync(path);writeFileSync(join(path,"payload"),"x");utimesSync(join(path,"payload"),old,old);utimesSync(path,old,old);}
 meshCollectRetainedBirthsV1(directory,[root],Date.now(),Date.now()+60_000,{mounted:()=>false},()=>false);
 expect(fixture.rows.map(row=>!existsSync(join(root,row.name)))).toEqual(fixture.rows.map(row=>row.retained));
});
