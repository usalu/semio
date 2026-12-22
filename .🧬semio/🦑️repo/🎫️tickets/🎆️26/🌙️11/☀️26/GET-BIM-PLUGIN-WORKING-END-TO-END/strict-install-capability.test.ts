import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import rows from "./strict-install-capability-cases.json" with {type:"json"};

test("the actual issued install capability does not bind source mode",async()=>{
 const base=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/",issuer=await import(base+"🏗️build/📥️caller/📤️child/🟦️.ts"),green=await import(base+"⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts"),db=new Database(":memory:");
 try{
  let first:string|undefined;
  for(const row of rows){
   const cap=await issuer.createBuildBootstrapCapabilitiesV1(process.cwd(),["repo","run","repo-mcp:install"],{SEMIO_BUILD_MODE:"release",SEMIO_BUILD_TOOL:"nx",SEMIO_REPO_INSTALL_SOURCE:row.source}),wire=JSON.stringify(cap);first??=wire;
   const actual=green.greenInstallSourcePolicyV1(row.source),oracle=db.query("select ?1 = 'green-only' as selected, ?1 = 'green-only' as refused").get(row.source) as {selected:number;refused:number};
   expect([actual.select,actual.refuse,wire===first]).toEqual([row.select,row.refuse,row.sameCapability]);
   expect([actual.select,actual.refuse]).toEqual([!!oracle.selected,!!oracle.refused]);
   expect(cap.launches).toContainEqual(["repo","run","repo-mcp:build"]);
  }
 }finally{db.close();}
});
