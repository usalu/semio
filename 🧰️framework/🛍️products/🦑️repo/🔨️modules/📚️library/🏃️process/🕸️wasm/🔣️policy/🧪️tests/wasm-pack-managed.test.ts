import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {resolveManagedWasmPackV1} from "../🟦️.ts";

test("managed wasm-pack is selected independently of the bindgen override",()=>{
 const port={prepared:()=>"/managed/wasm-pack",exists:()=>true,probe:()=>({status:0,stdout:"wasm-pack 0.13.1"}),version:()=>"0.13.1"};
 expect(resolveManagedWasmPackV1("/workspace",{SEMIO_TOOL_WASM_BINDGEN:"/other/wasm-bindgen"},port)).toBe("/managed/wasm-pack");
 expect(()=>resolveManagedWasmPackV1("/workspace",{}, {...port,probe:()=>({status:0,stdout:"wasm-pack 0.12.0"})})).toThrow("wasm-pack");
 expect(resolveManagedWasmPackV1("/workspace",{}, {...port,exists:()=>false})).toBeUndefined();
});

test("browser dependency group schedules the pinned wasm-pack",()=>{
 const source=readFileSync(new URL("../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("native.ts",source,ts.ScriptTarget.Latest,true);
 let selected:ts.IfStatement|undefined;
 const visit=(node:ts.Node):void=>{if(ts.isIfStatement(node)&&node.thenStatement.getText(tree).includes('tool("wasm-pack"'))selected=node;ts.forEachChild(node,visit);};visit(tree);
 expect(selected).toBeDefined();const predicate=new Function("kind","return "+selected!.expression.getText(tree));using sql=new Database(":memory:");
 for(const kind of ["wasm","browser-wasm","trunk"])expect(Number(predicate(kind))).toBe((sql.query("select ?1 in ('wasm','browser-wasm') selected").get(kind) as {selected:number}).selected);
});
