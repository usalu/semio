import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readBuildPreflightArgumentsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/🟦️.ts";
import {nativeGraphCyclesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/📡️worker/🟦️.ts";
import texts from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/📖️texts/🔣️.json" with {type:"json"};
import fixture from "./preflight-cycle-contract.json" with {type:"json"};

test("native cycle evidence agrees with independent relational checks",async()=>{
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE edge(id INTEGER PRIMARY KEY, source INTEGER, destination INTEGER)");
  fixture.graph.edges.forEach(([from,to],id)=>db.run("INSERT INTO edge VALUES (?,?,?)",[id,from,to]));
  const query=db.query<{accepted:number},[string,string,number]>(`WITH supplied(nodes, edges, count) AS (VALUES (?, ?, ?)),
  members AS (SELECT value FROM supplied,json_each(nodes)),
  chain AS (SELECT json_each.key AS position, edge.id, source, destination FROM supplied,json_each(edges) LEFT JOIN edge ON edge.id=json_each.value)
  SELECT (SELECT COUNT(*)=COUNT(DISTINCT value) AND MIN(value)>=0 AND MAX(value)<supplied.count FROM members)
  AND NOT EXISTS (SELECT 1 FROM chain a LEFT JOIN chain b ON b.position=(a.position+1)%json_array_length(supplied.edges)
   WHERE a.id IS NULL OR b.id IS NULL OR a.destination<>b.source OR a.source NOT IN (SELECT value FROM members)) AS accepted FROM supplied`);
  const original=fixture.graph.edges.map(([from,to])=>({from:fixture.graph.nodes[from],to:fixture.graph.nodes[to],kind:"dependsOn" as const,declarations:[]}));
  for(const row of fixture.reported){
   const reader=(async()=>[row]) as Parameters<typeof nativeGraphCyclesV1>[0];
   const accepted=query.get(JSON.stringify(row.component),JSON.stringify(row.edges),fixture.graph.nodes.length)?.accepted;
   if(accepted)expect(await nativeGraphCyclesV1(reader,original),row.id).toEqual([{component:fixture.graph.nodes,edges:original}]);
   else await expect(nativeGraphCyclesV1(reader,original),row.id).rejects.toThrow("Invalid graph cycle observation");
  }
 }finally{db.close();}
});

test("preflight diagnostic selects only authored language keys",()=>{
 const db=new Database(":memory:"),previous=process.env.SEMIO_LANGUAGE;
 try{
  const title=db.query<{message:string},[string,string,string]>("SELECT CASE ? WHEN char(101,110) THEN en WHEN char(100,101) THEN de ELSE en||char(32,47,32)||de END AS message FROM (SELECT ? AS en,? AS de)");
  for(const language of fixture.language){
   process.env.SEMIO_LANGUAGE=language;
   const expected=title.get(language,texts.arguments.en,texts.arguments.de)?.message;
   expect(()=>readBuildPreflightArgumentsV1(["preflight","--bad"])).toThrow(expected);
  }
 }finally{
  if(previous===undefined)delete process.env.SEMIO_LANGUAGE;
  else process.env.SEMIO_LANGUAGE=previous;
  db.close();
 }
});
