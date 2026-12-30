import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {checkoutTestStartCodeV1} from "../🟦️.ts";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import list from "../🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const root=join(import.meta.dirname,"../".repeat(11));

test("the changesets that stay on this machine are those of the Python oracle",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const kept=vectors.changesets.map(row=>checkoutTestStartCodeV1(row.paths).length>0);
 expect(kept).toEqual(vectors.changesets.map(row=>row.kept));
 expect(JSON.parse(run.stdout)).toEqual(kept);
});

test("every folder of the list is there and every lock is still in a listed file",()=>{
 expect(validateJsonSchemaSubset(schema,list,schema as never)).toEqual([]);
 expect(list.folders.filter(folder=>!existsSync(join(root,folder)))).toEqual([]);
 expect(list.locks.filter(lock=>!existsSync(join(root,lock.file))||!readFileSync(join(root,lock.file),"utf8").includes(lock.symbol))).toEqual([]);
 expect(checkoutTestStartCodeV1(list.locks.map(lock=>lock.file))).toEqual(list.locks.map(lock=>lock.file));
});

test("a changeset of start code is handed to no scheduler",async()=>{
 const path=list.locks[0]!.file,outcome=await offloadCheckoutTestV1({root,memoRoot:root,environment:{},file:path,overlay:{value:{entries:[{path,op:"delete",base:"0".repeat(64)}],gate:{kind:"tests",paths:[path]}},bytes:new Map()},budgetSeconds:1,language:"en"});
 expect(outcome).toMatchObject({kind:"local",reason:"start-code",submitted:false});
});
