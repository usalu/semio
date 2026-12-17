import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import rows from "./🐍️routing.json" with {type:"json"};

test("Python dependency routing uses its owned stores before compiler preparation",()=>{
 const ts=createRequire(import.meta.url)("typescript") as typeof import("typescript");
 const source=readFileSync(new URL("../../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts",import.meta.url),"utf8");
 const tree=ts.createSourceFile("native.ts",source,ts.ScriptTarget.Latest,true);
 const owner=tree.statements.find(ts.isClassDeclaration)?.members.find(member=>ts.isMethodDeclaration(member)&&member.name.getText(tree)==="runWithControl");
 if(!owner||!ts.isMethodDeclaration(owner)||!owner.body)throw Error("Native dependency owner required");
 const body=owner.body.getText(tree);
 expect(body.indexOf("prepareOwnedPythonDependenciesV1")).toBeGreaterThan(-1);
 expect(body.indexOf("prepareOwnedPythonDependenciesV1")).toBeLessThan(body.indexOf("preflightExistingRepositoryCompilerV1"));
 expect(body).toContain("reuseReady");
 const db=new Database(":memory:");
 const select=db.query("SELECT CASE WHEN ?1 = 'python' THEN 'workspace' WHEN ?1 GLOB 'python-?*' THEN substr(?1,8) ELSE NULL END AS project");
 for(const row of rows)expect((select.get(row.kind) as {project:string|null}).project).toBe(row.project);
 db.close();
});
