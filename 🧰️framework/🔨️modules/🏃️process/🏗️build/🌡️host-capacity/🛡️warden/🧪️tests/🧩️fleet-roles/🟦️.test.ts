/** 🧩️ Contract: what the warden reports as `others` names every process of the fleet program by its role, its own processes apart from the children without a booking of their own, with the measure, the same rows an independent Python oracle builds from the same tables.
 * @see ./🔣️.json
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {formatHostWardenHoldersV1,HOST_WARDEN_POLICY_V1,topWardenOthersV1,type HostWardenOtherV1,type HostWardenRowV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

type Command=keyof typeof vectors.commands|"boot";
const command=(name:Command):string=>name==="boot"?vectors.boot:vectors.commands[name];
const cases=vectors.cases.map(each=>({name:each.name,count:each.count??HOST_WARDEN_POLICY_V1.othersMaximum,subjects:each.subjects,rows:(each.rows as [number,number,number,number|null,Command][]).map(([pid,parent,memoryKilobytes,nonresidentKilobytes,name]):HostWardenRowV1=>({pid,parent,group:parent,memoryKilobytes,...nonresidentKilobytes===null?{}:{nonresidentKilobytes},stopped:false,elapsedSeconds:1,start:`s${pid}`,command:command(name)}))}));
const ours=(index:number):readonly HostWardenOtherV1[]=>topWardenOthersV1(cases[index]!.rows,cases[index]!.subjects.map(pid=>({pid})),cases[index]!.count);
const said=(index:number):string[]=>ours(index).map(row=>`${row.command.startsWith("role ")?row.command.slice(5):"other"} ${row.megabytes} ${row.processes}`);
const oracle=():HostWardenOtherV1[][]=>{
 const run=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{stdin:new TextEncoder().encode(JSON.stringify(cases))});
 expect(run.stderr.toString()).toBe("");
 return JSON.parse(run.stdout.toString()) as HostWardenOtherV1[][];
};

test("every case reads as the independent oracle reads it",()=>{
 const expected=oracle();
 cases.forEach((each,index)=>{
  const found=ours(index);
  expect({name:each.name,rows:found.map(row=>[row.pid,row.megabytes,row.processes,row.command.startsWith("role ")?row.command:""])}).toEqual({name:each.name,rows:expected[index]!.map(row=>[row.pid,row.megabytes,row.processes,row.command?.startsWith("role ")?row.command:""])});
  for(const row of found){expect(validateJsonSchemaSubset(schema.definitions.Other,row,schema)).toEqual([]);expect(row.megabytes).toBeGreaterThan(0);}
 });
});

test("each role says its own processes and its unbooked children",()=>{
 expect(said(0)).toContain("build-agent · own · footprint 260 2");
 expect(said(0)).toContain("replica · own · footprint 2636 1");
 expect(said(0)).toContain("replica · children · footprint 87 1");
 expect(said(0)).toContain("other 3 1");
 for(const role of["graph","pool","ready","compile-health","fleet-power","fleet-host","fleet-mesh"])expect(said(0).some(line=>line.startsWith(`${role} · own · footprint `))).toBe(true);
 expect(said(1)).toContain("build-agent · children · footprint 585 2");
});

test("a booking takes a process out with everything below it",()=>{
 expect(said(2)).toContain("build-agent · children · footprint 68 1");
 expect(said(3).some(line=>line.startsWith("pool "))).toBe(false);
});

test("what is gone or unmeasured is absent, never 0, and what only the resident set tells says so",()=>{
 expect(said(4).filter(line=>!line.startsWith("other"))).toEqual(["replica · own · footprint 2636 1"]);
 expect(said(5)).toContain("build-agent · own · resident 226 1");
 expect(said(5)).toContain("pool · children · resident 976 2");
 expect(said(5).some(line=>line.startsWith("graph "))).toBe(false);
 expect(said(6).every(line=>line.includes(" · resident "))).toBe(true);
});

test("a command that only names a role script stays with its group and role rows push no consumer out",()=>{
 expect(said(7)).toEqual(["other 492 3"]);
 expect(said(8).filter(line=>line.startsWith("other"))).toEqual(["other 8 1","other 7 1"]);
});

test("a refusal names the roles that hold the most",()=>{
 expect(formatHostWardenHoldersV1({others:ours(0)})).toStartWith("role replica · own · footprint 2636 MB");
});

test("the roles of the schema are every sidecar of the topology and every role the agent runs as a child",()=>{
 const topology=JSON.parse(readFileSync(new URL("../../../../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🔣️.json",import.meta.url),"utf8")) as {sidecars:{children:{name:string;script:string;arguments:string[]}[]}};
 const declared=[...topology.sidecars.children,...["graph","pool","ready","spool"].map(name=>({name,script:topology.sidecars.children[0]!.script,arguments:[name]}))];
 const rows=declared.map((child,index):HostWardenRowV1=>({pid:100+index,parent:1,group:1,memoryKilobytes:2048,stopped:false,elapsedSeconds:1,start:"",command:`/opt/bun/bun /work/semio/${child.script} ${child.arguments.join(" ")}`}));
 expect(topWardenOthersV1(rows,[],0).map(row=>row.command)).toEqual(declared.map(child=>`role ${child.name} · own · resident`));
});
