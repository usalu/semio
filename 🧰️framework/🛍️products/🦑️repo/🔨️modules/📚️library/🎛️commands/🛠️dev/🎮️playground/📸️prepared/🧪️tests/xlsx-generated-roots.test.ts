import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {reactPlaygroundGeneratorTargetsV1} from "../../../📡️scan-feed/⚛️react/🟦️.ts";
import fixture from "./xlsx-generated-roots.json" with {type:"json"};

test("XLSX generated inputs follow selected component and engine package closures",()=>{
 const db=new Database(":memory:");
 try{
  db.run("create table roots(path text primary key)");
  db.run("create table edges(owner text, dependency text)");
  for(const edge of fixture.dependencies) db.run("insert into edges values (?,?)",[edge.owner,edge.dependency]);
  const expectedRoots=[...fixture.entries.filter(row=>fixture.selected.includes(row.pluginId)).map(row=>row.cratePath),...fixture.engineOwners,...fixture.support];
  const actual=reactPlaygroundGeneratorTargetsV1(fixture.entries,new Set(fixture.selected),fixture.engineOwners,fixture.support,fixture.contracts,roots=>{
   expect(roots).toEqual(expectedRoots);
   for(const root of roots) db.run("insert or ignore into roots values (?)",[root]);
   const crates=db.query<{directory:string},[]>("with recursive reach(path) as (select path from roots union select edges.dependency from edges join reach on edges.owner=reach.path) select path as directory from reach").all();
   return {crates,unsupported:[]};
  });
  expect([...actual].sort()).toEqual(["office:generate","renderer:generate"]);
  expect(()=>reactPlaygroundGeneratorTargetsV1(fixture.entries,new Set(fixture.selected),fixture.engineOwners,fixture.support,fixture.contracts,()=>({crates:[],unsupported:["patch"]}))).toThrow();
 }finally{db.close();}
});
