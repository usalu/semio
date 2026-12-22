import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";

test("cargo collector imports the shared image lease binding",async()=>{
 const owner=new URL("../⌨️command/🟦️.ts",import.meta.url),source=ts.createSourceFile(owner.pathname,readFileSync(owner,"utf8"),ts.ScriptTarget.Latest,true),binding="withNativeDirectorySharedReadV1";
 const declaration=source.statements.find(row=>ts.isImportDeclaration(row)&&row.importClause?.namedBindings&&ts.isNamedImports(row.importClause.namedBindings)&&row.importClause.namedBindings.elements.some(item=>item.name.text===binding));
 expect(declaration).toBeDefined();
 if(!declaration||!ts.isImportDeclaration(declaration)||!ts.isStringLiteral(declaration.moduleSpecifier))throw Error("Missing shared image lease import");
 const module=await import(new URL(declaration.moduleSpecifier.text,owner).href);
 expect(typeof module[binding]).toBe("function");
});
