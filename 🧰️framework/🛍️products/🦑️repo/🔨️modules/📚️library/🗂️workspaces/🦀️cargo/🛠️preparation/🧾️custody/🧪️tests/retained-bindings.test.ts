import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./retained-bindings.json" with {type:"json"};
import * as overlay from "../../../../../🎛️commands/🛠️dev/📸️cut/🟦️.ts";

test("retained bridge binds its actual overlay authority functions",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("custody.ts",source,ts.ScriptTarget.Latest,true),imports=tree.statements.filter(ts.isImportDeclaration).flatMap(row=>{const bindings=row.importClause?.namedBindings;return bindings&&ts.isNamedImports(bindings)?bindings.elements.filter(x=>!x.isTypeOnly).map(x=>x.name.text):[]});
 for(const name of fixture.names){expect(typeof (overlay as Record<string,unknown>)[name]).toBe("function");expect(imports).toContain(name);}
});
