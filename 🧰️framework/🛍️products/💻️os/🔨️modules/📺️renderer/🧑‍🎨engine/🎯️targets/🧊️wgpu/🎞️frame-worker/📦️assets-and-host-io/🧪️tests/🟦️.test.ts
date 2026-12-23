import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {MESH_DELIVERY_CATALOG} from "@semio-tech/assets/mesh/catalog";
import {meshWorkerTransportUrlV1} from "../🥽️delivery.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

test("worker accepts only public mesh identities or their exact authored delivery paths",()=>{
 using db=new Database(":memory:");
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
 db.run("create table mesh(public text, delivery text)");
 for(const row of MESH_DELIVERY_CATALOG)db.query("insert into mesh values(?,?)").run(row.url,`/mesh/${row.path}`);
 for(const row of fixture.cases){
  const found=db.query("select delivery from mesh where public=?1 or delivery=?1").all(row.url) as {delivery:string}[];
  const expected=row.url.startsWith("/mesh/")?found.length===1?found[0]!.delivery:null:row.url;
  expect(expected,row.id).toBe(row.output);
  if(row.valid)expect<string|null>(meshWorkerTransportUrlV1(row.url,MESH_DELIVERY_CATALOG),row.id).toBe(row.output);
  else expect(()=>meshWorkerTransportUrlV1(row.url,MESH_DELIVERY_CATALOG),row.id).toThrow();
 }
 for(const row of MESH_DELIVERY_CATALOG){const delivered=meshWorkerTransportUrlV1(row.url,MESH_DELIVERY_CATALOG);expect(meshWorkerTransportUrlV1(delivered,MESH_DELIVERY_CATALOG),row.url).toBe(delivered);}
 const ambiguous=[{url:"/mesh/a.glb",source:"a.glb",path:"b.glb"},{url:"/mesh/b.glb",source:"c.glb",path:"c.glb"}];
 expect(()=>meshWorkerTransportUrlV1("/mesh/b.glb",ambiguous)).toThrow("Ambiguous mesh transport");
});
