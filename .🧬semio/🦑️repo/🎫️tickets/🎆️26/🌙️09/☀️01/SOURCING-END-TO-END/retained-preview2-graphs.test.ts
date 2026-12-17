import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import ts from"typescript";
import{assertRetainedHubPreview2SourceV1,assertRetainedPreview2DependenciesV1}from"../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/📸️retained-preview2/🟦️.ts";
import{receiveOrOpenScriptProcessInvocationV1,createIssuedResourceControlV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import schema from"../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/📸️retained-preview2/🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./retained-preview2-graphs.json"with{type:"json"};
test("held and current Preview2 graphs match the independent closed graph oracle",()=>{
 const root=process.cwd(),held="/Users/ueli/.lv/o/3f08/c/c12174b71443",files=schema.definitions.Policy.const.sourceFiles,db=new Database(":memory:");
 try{db.exec("create table graphs(value text primary key)");for(const graph of fixture.graphs)db.query("insert into graphs values (?)").run(JSON.stringify(graph));for(const row of fixture.cases){const base=row.source==="held"?held:root,patch=readFileSync(join(base,files.patch),"utf8")+row.suffix,wasi=readFileSync(join(base,files.wasi),"utf8"),formats=readFileSync(join(base,files.formats),"utf8"),tree=ts.createSourceFile("patch.ts",patch,ts.ScriptTarget.Latest,true),imports=tree.statements.filter(ts.isImportDeclaration).map(item=>(item.moduleSpecifier as import("typescript").StringLiteral).text),known=db.query("select count(*) as n from graphs where value=?").get(JSON.stringify(imports)) as{n:number},oracle=known.n===1&&!/\b(?:import|require)\s*\(/u.test(patch);expect(oracle,row.name).toBe(row.valid);if(row.valid)expect(()=>assertRetainedPreview2DependenciesV1(patch,wasi,formats),row.name).not.toThrow();else expect(()=>assertRetainedPreview2DependenciesV1(patch,wasi,formats),row.name).toThrow();}}
 finally{db.close();}
});
test("the actual held cut passes its receipt-bound Preview2 source preflight",async()=>{await receiveOrOpenScriptProcessInvocationV1(process.env,"test:preview2-cut",async invocation=>{const control=createIssuedResourceControlV1(invocation,"test:preview2-cut",30000);await assertRetainedHubPreview2SourceV1("/Users/ueli/.lv/o/3f08/c/c12174b71443",control);});},30000);
