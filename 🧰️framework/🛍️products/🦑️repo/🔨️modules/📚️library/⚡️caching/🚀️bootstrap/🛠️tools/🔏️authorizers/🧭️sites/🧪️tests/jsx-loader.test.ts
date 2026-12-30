import {expect,test} from "bun:test";
import ts from "typescript";
import cases from "./jsx-loader.json" with {type:"json"};
import {closureLiteralSitesV1} from "../🟦️.ts";

test("captured JSX and TSX imports agree with the TypeScript parser",()=>{
 for(const row of cases){
  const tree=ts.createSourceFile(row.path,row.source,ts.ScriptTarget.Latest,true,row.path.endsWith(".tsx")?ts.ScriptKind.TSX:ts.ScriptKind.JSX);
  expect((tree as ts.SourceFile&{parseDiagnostics:readonly ts.Diagnostic[]}).parseDiagnostics).toHaveLength(0);
  const output=ts.transpileModule(row.source,{fileName:row.path,compilerOptions:{jsx:ts.JsxEmit.ReactJSXDev,module:ts.ModuleKind.ESNext}}).outputText;
  const compiled=ts.createSourceFile("compiled.js",output,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const imports=compiled.statements.filter(ts.isImportDeclaration).map(node=>(node.moduleSpecifier as ts.StringLiteral).text).sort();
  expect(imports).toEqual([...row.expected].sort());
  expect(closureLiteralSitesV1(row.path,row.source).map(site=>site.specifier).sort()).toEqual([...row.expected].sort());
 }
});


test("the portable adapter refuses automatic JSX rather than omitting a runtime edge",async()=>{
 const {resolve}=await import("node:path");
 const {createPortableTranspilerV1}=await import(resolve(process.cwd(),"🧰️framework/🔨️modules/⚙️runtime/🪶️portable/🔬️source/🟦️.ts"));
 const compiler=createPortableTranspilerV1({loader:"tsx",jsxRuntime:"automatic-development"});
 expect(()=>compiler.scan(cases[0]!.source)).toThrow();expect(()=>compiler.transformSync(cases[0]!.source)).toThrow();
});
