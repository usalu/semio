import{expect,test}from"bun:test";
import{resolve}from"node:path";
import{readFileSync}from"node:fs";
import{createHash}from"node:crypto";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import fixture from"./🔣️.json" with{type:"json"};
import{graphPublicationRootsV1,graphPublicationWithWorkspaceRootV1}from"../../🟦️.ts";

const publication=(environment:Record<string,string|undefined>)=>({directory:"/d",toolingIdentity:"0".repeat(64),files:[],environment,generationHolds:()=>true}) as never;

/** 🏠️ Contract: a publication from a snapshot lane reads its sources from the snapshot and its machine state from the live root; a live caller has one root for both. */
test("a snapshot publication caller splits source and machine roots, a live caller has one",()=>{
 const snapshot=resolve("/tmp/semio-snapshot-lane/source-1"),live=resolve("/tmp/semio-live-root");
 expect(graphPublicationRootsV1({workspaceRoot:snapshot,originalRoot:live})).toEqual({source:snapshot,machine:live});
 expect(graphPublicationRootsV1({workspaceRoot:live})).toEqual({source:live,machine:live});
 expect(graphPublicationRootsV1({workspaceRoot:live,originalRoot:live})).toEqual({source:live,machine:live});
});

/** 🏠️ The watched source names the funded namespace; only physical storage uses the machine root. */
test("a forwarded snapshot publication selects the issued source namespace",()=>{
 expect(new Ajv().compile(fixture.schema)(fixture.cases)).toBe(true);
 const sourceText=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),db=new Database(":memory:");
 try{
  const oracle=db.query("select case when ? = ? then 1 else 0 end as same");
  for(const row of fixture.cases){
   const roots=graphPublicationRootsV1({workspaceRoot:row.source,originalRoot:row.machine}),filled=graphPublicationWithWorkspaceRootV1(publication({SEMIO_NX_GRAPH_STORAGE:"/s"}),roots.source) as unknown as{environment:Record<string,string>};
   const key=(root:string)=>createHash("sha256").update(JSON.stringify([root.replaceAll("\\","/"),"b".repeat(64),"c".repeat(64)])).digest("hex").slice(0,20);
   expect(filled.environment.NX_WORKSPACE_ROOT_PATH).toBe(row.source);
   expect(key(filled.environment.NX_WORKSPACE_ROOT_PATH)).toBe(key(row.source));
   expect(Number(key(roots.source)===key(roots.machine))).toBe((oracle.get(row.source,row.machine) as{same:number}).same);
  }
  expect(sourceText).toContain("value=graphPublicationWithWorkspaceRootV1(value,source)");
 }finally{db.close();}
});
