/** 🧬️ Contract: the owner digests of a sealed read equal an independent Python model whatever the order of the rows, and the verdict groups the rows by number: it keeps no text of any row beyond the owner it hashes.
 * @see ../../🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {sealVerdictV1} from "../../🟨️.mjs";
import fixture from "./🔣️.json";

const rowsOf=(row:{take:string;only?:string[]})=>row.take==="all"?fixture.rows:row.take==="reversed"?[...fixture.rows].reverse():row.take==="none"?[]:fixture.rows.filter(each=>row.only!.includes(each.path));
const verdict=(rows:readonly unknown[])=>sealVerdictV1({rounds:0,staleCount:0,stale:[],membershipMoved:false,admissionMoved:false,projects:fixture.projects,rows:rows as never});

test("the owner digests equal the independent Python model on every case",()=>{
  const model=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
  expect(model.stderr).toBe("");
  const expected=JSON.parse(model.stdout) as Record<string,string>[];
  fixture.cases.forEach((row,at)=>{
    const owners=verdict(rowsOf(row as {take:string;only?:string[]})).owners;
    expect(owners,row.name).toEqual(expected[at]);
    expect(Object.keys(owners),row.name).toEqual(Object.keys(expected[at]));
  });
  expect(Object.keys(expected[0]).sort()).toEqual(["(workspace)","app","inner","lib","🧩"].sort());
});

test("a row iterable that is no array gives the same digests",()=>{
  expect(verdict(new Set(fixture.rows) as never).owners).toEqual(verdict(fixture.rows).owners);
});

test("an owner named like an object prototype keeps its digest as an own entry",()=>{
  const owners=sealVerdictV1({rounds:0,staleCount:0,stale:[],membershipMoved:false,admissionMoved:false,projects:{"__proto__":{root:"pkg/p"}},rows:[{kind:"file",path:"pkg/p/a",fact:1}] as never}).owners;
  expect(Object.keys(owners)).toEqual(["__proto__"]);
});
