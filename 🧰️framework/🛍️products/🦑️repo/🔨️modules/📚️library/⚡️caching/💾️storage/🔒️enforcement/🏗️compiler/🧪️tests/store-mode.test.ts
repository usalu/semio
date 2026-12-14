import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import ts from "typescript";
import fixture from "./store-mode.json" with {type:"json"};

test("compiler store projects its admitted mode into retained environments",()=>{
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("store.ts",text,ts.ScriptTarget.Latest,true);let property:ts.PropertyAssignment|undefined;
 const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="store"&&node.initializer&&node.initializer.getText(tree).includes("CARGO_BUILD_BUILD_DIR")){const find=(child:ts.Node)=>{if(ts.isPropertyAssignment(child)&&child.name.getText(tree)==="environment")property=child;ts.forEachChild(child,find);};find(node.initializer);}ts.forEachChild(node,visit);};visit(tree);if(!property)throw Error("Actual compiler store environment required");
 const expression=(property as ts.PropertyAssignment).initializer.getText(tree),make=new Function("nativeEnvironment","mode","home","targetDirectory","buildDirectory","opened","unitCacheRootV1","wrapperEnvironment","temporary","captureDirectory","return "+expression),db=new Database(":memory:");
 try{for(const row of fixture.cases){const environment=make({SEMIO_BUILD_MODE:row.incoming??undefined},row.mode,"home","target","build",{root:"root"},()=>"unit",()=>({}),"tmp","capture"),expected=db.query("select ?").values(row.mode)[0]![0];expect(environment.SEMIO_BUILD_MODE).toBe(expected);expect(environment.CARGO_TARGET_DIR).toBe("target");}}finally{db.close();}
});
