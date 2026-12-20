import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {greenContractCompatibleV1} from "../🟦️.ts";

type Case={name:string;kind:"ledger"|"capacity-policy";embedded:unknown;live:unknown;compatible:boolean};
const vectors=JSON.parse(readFileSync(join(import.meta.dir,"🔣️.json"),"utf8")) as {cases:Case[]};
const admission=join(import.meta.dir,"..","..","..","..","..","..","..","🏗️build","⌨️command","🛂️admission","🧪️tests","🤝️compatibility","🔣️.json");

function apply(document:any,step:{op:string;at:string;value?:unknown}):void{
 const parts=step.at.split("/").slice(1),last=parts.pop()!;
 let node=document;for(const part of parts)node=node[part];
 if(step.op==="push")node[last].push(step.value);else if(step.op==="remove")Array.isArray(node)?node.splice(Number(last),1):delete node[last];else node[last]=step.value;
}

test("the kinds equal the hand-written vectors and the independent Python oracle",()=>{
 const run=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=run.stdout.split("\n").filter(Boolean).map(line=>JSON.parse(line) as {name:string;compatible:boolean});
 expect(oracle.length).toBe(vectors.cases.length);
 vectors.cases.forEach((row,index)=>{
  expect(oracle[index]!.compatible,`oracle: ${row.name}`).toBe(row.compatible);
  expect(greenContractCompatibleV1(row.kind,JSON.stringify(row.embedded),JSON.stringify(row.live)),row.name).toBe(row.compatible);
 });
});

test("the facts kind equals the vectors of the admission that the binary and its oracle share",()=>{
 const file=JSON.parse(readFileSync(admission,"utf8")) as {bases:Record<string,unknown>;cases:{name:string;base:string;edits:{op:string;at:string;value?:unknown}[];compatible:boolean}[]};
 const cargo=JSON.parse(readFileSync(join(import.meta.dir,"..","..","..","..","..","..","..","🏗️build","⌨️command","🦀️cargo","📥️request","🧬️schema","🔣️.json"),"utf8"));
 for(const row of file.cases){
  const base=row.base==="cargo"?cargo:file.bases[row.base],live=structuredClone(base);
  row.edits.forEach(step=>apply(live,step));
  expect(greenContractCompatibleV1("facts",JSON.stringify(base),JSON.stringify(live)),row.name).toBe(row.compatible);
 }
});

test("a text that is not JSON is never compatible, an equal text always is",()=>{
 expect(greenContractCompatibleV1("facts","not json","not json")).toBe(true);
 expect(greenContractCompatibleV1("facts","{}","not json")).toBe(false);
 expect(greenContractCompatibleV1("ledger","{}","[]")).toBe(false);
});
