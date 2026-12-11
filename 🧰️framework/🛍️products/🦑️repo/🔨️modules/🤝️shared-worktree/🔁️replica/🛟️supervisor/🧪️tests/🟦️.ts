/** 🧪️ Plays the language-agnostic fixture of the supervision rules (`🧫️fixtures/🔣️.json`) against the TypeScript supervisor; the Rust crate plays the same file and an independent Python oracle recomputes the stall rule, the stamp, the shim end rule and the restart timeline.
 * @see ../🧬️schema/🔣️.json
 * @see ./🦀️.rs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {bootLimitsV1,directiveVerdictV1,stallDueV1,stampLogLineV1} from "../🟦️.ts";

const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🔣️.json"),"utf8")) as {limits:{env:Record<string,string>;expected:unknown}[];stall:{phase:string;progressAtMs:number;nowMs:number;stallMs:number;expected:boolean}[];stamp:{line:string;atMs:number;expected:string}[]};

test("the fixture follows its schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$ref:"#/definitions/Fixture",definitions:schema.definitions});
 expect(check(fixture),JSON.stringify(check.errors?.[0])).toBe(true);
});

test("the boot limits, the stall rule and the log stamp match the fixture",()=>{
 for(const item of fixture.limits)expect<unknown>(bootLimitsV1(item.env),JSON.stringify(item.env)).toEqual(item.expected);
 for(const item of fixture.stall)expect(stallDueV1(item.phase,item.progressAtMs,item.nowMs,item.stallMs),JSON.stringify(item)).toBe(item.expected);
 for(const item of fixture.stamp)expect(stampLogLineV1(item.line,item.atMs),item.line).toBe(item.expected);
});

test("an independent python oracle agrees with every vector",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stdout+run.stderr).toBe(0);
});

test("an order file gets the verdict of the fixture",()=>{
 const rows=(fixture as unknown as {directive:{name:string;present:boolean;content?:unknown;originId:string;handled:number;expected:string}[]}).directive;
 expect(rows.length).toBeGreaterThan(10);
 for(const row of rows){
  const got=directiveVerdictV1(row.present?row.content:undefined,row.originId,row.handled),label=got.kind==="refused"?`refused-${got.why}`:got.kind;
  expect(label,row.name).toBe(row.expected);
 }
});
