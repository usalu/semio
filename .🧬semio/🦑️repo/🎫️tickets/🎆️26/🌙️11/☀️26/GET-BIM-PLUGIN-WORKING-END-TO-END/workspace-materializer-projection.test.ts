import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {isAbsolute} from "node:path";
import ts from "typescript";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import rows from "./workspace-materializer-vectors.json" with {type:"json"};
import schema from "./workspace-materializer-vectors.schema.json" with {type:"json"};
test("workspace route projects both exact frontend names to the existing native materializer gate",()=>{
 expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const native=readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs","utf8");expect(native).toContain("configure_source_materializer(&mut command, &executable, kind);");expect(native).toContain('if kind == \"workspace\" || kind == \"build\"'.replaceAll('\\\"','\"'));
 const productionRows=JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests/🔣️.json","utf8")).materializerProjection;expect(productionRows).toEqual(rows);
 const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧱️materialization/🟦️.ts",source=readFileSync(path,"utf8"),tree=ts.createSourceFile("gate.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==="nativeSourceMaterializerV1")!,code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return nativeSourceMaterializerV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,gate=new Function("port","isAbsolute","registeredToolExecutableV1",code)({environment:"SEMIO_NATIVE_SOURCE_MATERIALIZER"},isAbsolute,() => "/authorized/repo"),db=new Database(":memory:");
 try{for(const row of rows){const environment=row.projected?{SEMIO_NATIVE_SOURCE_MATERIALIZER:"/authorized/repo"}:{},actual=gate("/repo",environment);const expected=Boolean((db.query("select ?1 in ('workspace','build') as yes").get(row.kind) as any).yes);expect(actual!==undefined,row.kind).toBe(expected);}expect(gate("/repo",{SEMIO_NATIVE_SOURCE_MATERIALIZER:"/different/repo"})).toBeUndefined();expect(gate("/repo",{SEMIO_NATIVE_SOURCE_MATERIALIZER:"relative"})).toBeUndefined();}finally{db.close();}
});

