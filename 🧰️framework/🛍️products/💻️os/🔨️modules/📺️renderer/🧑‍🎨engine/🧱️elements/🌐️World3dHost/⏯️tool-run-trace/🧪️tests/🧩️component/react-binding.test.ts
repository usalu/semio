import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import fixture from "./react-binding.json" with {type:"json"};

test("the World3d trace imports its state hook from the renderer React port",()=>{
 const file=ts.createSourceFile(fixture.module,readFileSync(new URL(fixture.module,import.meta.url),"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
 const imports=file.statements.filter(ts.isImportDeclaration).filter(row=>ts.isStringLiteral(row.moduleSpecifier)&&row.moduleSpecifier.text.endsWith("⚛️react-port/🟦️.ts"));
 expect(imports).toHaveLength(1);
 const bindings=imports[0]!.importClause?.namedBindings;
 expect(bindings&&ts.isNamedImports(bindings)&&bindings.elements.some(row=>row.name.text===fixture.binding)).toBe(true);
 const port=ts.createSourceFile(fixture.port,readFileSync(new URL(fixture.port,import.meta.url),"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
 expect(port.statements.some(row=>ts.isExportDeclaration(row)&&row.exportClause&&ts.isNamedExports(row.exportClause)&&row.exportClause.elements.some(item=>item.name.text===fixture.binding))).toBe(true);
});
