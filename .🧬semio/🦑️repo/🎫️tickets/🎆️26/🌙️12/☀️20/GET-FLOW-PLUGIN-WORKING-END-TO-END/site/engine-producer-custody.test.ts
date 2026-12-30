import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import ts from "typescript";
const cases=[
 {path:"🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/📜️script.ts",smoke:true},
 {path:"🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust/📜️script.ts",smoke:false},
 {path:"🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/📜️script.ts",smoke:false},
];
test("each engine carries the real producer publication callback",async()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){const source=await readFile(row.path,"utf8"),tree=ts.createSourceFile(row.path,source,ts.ScriptTarget.Latest,true),cls=tree.statements.find(x=>ts.isClassDeclaration(x)&&x.name?.text==="WasmScript") as import("typescript").ClassDeclaration,method=cls.members.find(x=>ts.isMethodDeclaration(x)&&x.name.getText(tree)==="run") as import("typescript").MethodDeclaration,body=method.getText(tree);
 const actual={dispatch:body.includes("withStaticProducerDispatchV1"),callback:body.includes("onPublished"),published:body.includes("onPublished:published"),ordinary:body.includes("else await build(control,undefined)"),smoke:body.includes("withProducedWasmPackageTaskV1")};
 const oracle=db.query("select 1 dispatch, 1 callback, 1 published, 1 ordinary, ? smoke").get(Number(row.smoke)) as Record<string,number>;
 for(const key of Object.keys(oracle))expect(Number(actual[key as keyof typeof actual]),row.path+" "+key).toBe(oracle[key]);
 }}finally{db.close()}
});
