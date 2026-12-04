import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {projectFrameIndexV1} from "../../🧩️assembly/💾️publication/project-frames.mjs";
import fixture from "./project-scope.json" with {type:"json"};

test("empty project frames respect their serialized byte budget",()=>{
 expect(projectFrameIndexV1({},1,undefined).value).toBeUndefined();
 expect(JSON.stringify(projectFrameIndexV1({},2,undefined).value)).toBe("{}");
});

test("project frames retain exact owner neighbors and byte windows within budget",()=>{
 const db=new Database(":memory:");
 try{
  db.exec("create table owners(name text primary key,root text);create table edges(source text,target text)");
  const index=projectFrameIndexV1(fixture.owners,16384,undefined);
  const tiny=projectFrameIndexV1(fixture.owners,1,undefined);
  for(const [name,root] of Object.entries(fixture.owners))db.query("insert into owners values(?,?)").run(name,root);
  for(const [name,targets] of Object.entries(fixture.edges)){
   for(const target of targets)db.query("insert into edges values(?,?)").run(name,target);
   const owner={name,edges:targets.map(target=>({target}))};
   index.visit(owner);
   tiny.visit(owner);
   if(name!=="broken"){index.member(name,2,4);tiny.member(name,2,4);}
   const sql=db.query("select distinct target from edges where source=? and (target='*' or target in (select name from owners)) order by target").all(name) as {target:string}[];
   expect([...index.value![name]!.neighbors].sort()).toEqual(sql.map(row=>row.target));
  }
  expect(index.value?.b?.offset).toBe(2);
  expect(index.value?.b?.length).toBe(4);
  expect(tiny.value).toBeUndefined();
  for(const row of fixture.cases){
   const closure=db.query("with recursive reachable(name) as (select ? union select o.name from reachable r join edges e on e.source=r.name join owners o on (e.target='*' or o.name=e.target)) select name from reachable order by name").all(row.name) as {name:string}[];
   expect([...closure.map(r=>r.name),"global"].sort()).toEqual(row.fragments);
  }
 }finally{db.close();}
});
