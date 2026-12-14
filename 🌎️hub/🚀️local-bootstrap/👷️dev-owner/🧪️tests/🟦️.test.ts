import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import ts from "typescript";

test("local Hub retains and publishes authenticated groups only for the selected source",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("owner.ts",source,ts.ScriptTarget.Latest,true),names=["selectedLocalHubFactoryGroupsV1","requiresRetainedLocalHubSourceV1","serveRetainedLocalHubCatalogV1"],nodes=names.map(name=>file.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name));
 expect(nodes.every(Boolean)).toBe(true);
 const code=ts.transpileModule(nodes.map(node=>node!.getText(file).replace(/^export /u,"")).join("\n")+";return {selectedLocalHubFactoryGroupsV1,requiresRetainedLocalHubSourceV1,serveRetainedLocalHubCatalogV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");try{for(const scenario of [{explicit:false,cut:false,groups:false},{explicit:true,cut:false,groups:false},{explicit:true,cut:false,groups:true},{explicit:true,cut:true,groups:false},{explicit:true,cut:true,groups:true}]){
  const events:string[]=[],selection=[{pluginId:"stdio"},{pluginId:"pdf"}],host={},control={},actual={},groups=scenario.groups?[{plugin:"pdf"}]:[];
  const api=new Function("componentSnapshotFactoryRostersV1","withRetainedLocalHubSourceV1","withPublishedRetainedMixedCatalogV1","withRetainedMaterializedTrustedCatalogBundleV1",code)((root:string,ids:Set<string>)=>{expect([root,[...ids]]).toEqual(["/source",["stdio","pdf"]]);return groups;},async(h:unknown,c:unknown,body:any)=>{expect([h,c]).toEqual([host,control]);events.push("source");return body({root:"/source"});},async(h:unknown,c:unknown,s:unknown,ids:unknown,body:any)=>{expect([h,c,s,ids]).toEqual([host,control,selection,["pdf"]]);events.push("mixed");return body({},actual);},async(h:unknown,c:unknown,s:unknown,body:any)=>{expect([h,c,s]).toEqual([host,control,selection]);events.push("single");return body({},actual,async()=>events.push("publish"));});
  const expected=Boolean((db.query("select ?1 or (?2 and ?3) value").get(Number(scenario.cut),Number(scenario.explicit),Number(scenario.groups)) as {value:number}).value);
  expect(api.requiresRetainedLocalHubSourceV1({sourceCut:scenario.cut,packages:scenario.explicit?"stdio,pdf":undefined},"/source",selection)).toBe(expected);
  const result=await api.serveRetainedLocalHubCatalogV1(host,control,selection,async(c:unknown)=>{expect(c).toBe(scenario.groups?actual:control);events.push("serve");return "served";});
  expect(result).toBe("served");expect(events).toEqual(scenario.groups?["source","mixed","serve"]:["source","single","publish","serve"]);
 }}finally{db.close();}
});

test("the ordinary dev owner routes grouped selections through private retained custody",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("owner.ts",source,ts.ScriptTarget.Latest,true),owner=file.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="DevLocalHubScript");
 expect(owner).toBeDefined();const body=owner!.getText(file);
 expect(body).toContain("requiresRetainedLocalHubSourceV1(request,this.repoRoot,selection)");
 expect(body).toContain("serveRetainedLocalHubCatalogV1(host,context.control,selection");
 expect(body).toContain("withBuiltLocalHubHostV1(this.invocation,phase,serve,{snapshotSourceRoot})");
 expect(body).toContain("withCheckoutSnapshotV1({workspace:this.repoRoot");
 expect(body).toContain("...(!request.packages?{developmentState:true}:{})");
 expect(body).toContain("Retained Hub requires an IPv4 loopback URL");
});
