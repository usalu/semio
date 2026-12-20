import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import authored from "../../🔣️policy.json";
import fixture from "../🧫️fixtures/mapping-custody.json";
import {checkLeaseOrderV1,classifyLeaseResourceV1,readLeaseOrderPolicyV1} from "../../🟦️.ts";

const here=import.meta.dir,live=readLeaseOrderPolicyV1(authored);
const expand=(text:string)=>text.replace("{mapping}",fixture.mapping).replace("{image}",fixture.image);
const oracle=(()=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py")],{input:JSON.stringify({fixture,policy:authored}),encoding:"utf8"});if(run.status!==0)throw Error("Python mapping custody oracle failed: "+run.stderr);return JSON.parse(run.stdout) as Record<string,boolean>;})();

test("the mapping of a native image precedes every lease whose files live in the image, so a build that holds it shared and then captures, publishes or builds is in order, and the other classes keep their order",()=>{
 expect(classifyLeaseResourceV1(live,fixture.mapping)).toMatchObject({id:"image-mapping",rank:7});
 expect(fixture.cases.length).toBeGreaterThan(10);
 for(const row of fixture.cases){
  const held=row.held.map((resource,index)=>({directory:fixture.directory,resource:expand(resource),mode:"shared" as const,atMs:index+1,task:1}));
  const actual=checkLeaseOrderV1(live,held,{directory:fixture.directory,resource:expand(row.requested),mode:"shared",nonblocking:false})!==undefined;
  expect({name:row.name,actual}).toEqual({name:row.name,actual:row.outOfOrder});
  expect({name:row.name,oracle:oracle[row.name]}).toEqual({name:row.name,oracle:row.outOfOrder});
 }
});

test("every edge from the mapping of a native image to a class its build requests under it is declared with a reason in both languages",()=>{
 const edges=authored.allowed.filter(edge=>edge.from==="image-mapping");
 expect(edges.map(edge=>edge.to).sort()).toEqual(["artifact","cargo-coordination","cargo-custody","compiler-capacity","toolchain"]);
 for(const edge of edges){expect(edge.reason.en.length).toBeGreaterThan(40);expect(edge.reason.de.length).toBeGreaterThan(40);}
});
