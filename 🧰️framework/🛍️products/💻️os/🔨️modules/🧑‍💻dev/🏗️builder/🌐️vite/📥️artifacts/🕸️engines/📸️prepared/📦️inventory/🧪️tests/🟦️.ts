import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {Script} from "node:vm";
import ts from "typescript";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import {exactPreparedRendererPackageV1} from "../🟦️.ts";

test("neutral retained renderer inventory agrees with SQLite",()=>{
 const schema={type:"object",required:["version","name","base","cases"],additionalProperties:false,properties:{version:{const:1},name:{type:"string"},base:{type:"string"},cases:{type:"array",items:{type:"object",required:["label","name","files","declared","accept"],additionalProperties:false,properties:{label:{type:"string"},name:{type:"string"},files:{type:"array",items:{type:"string"}},declared:{type:"array",items:{type:"string"}},accept:{type:"boolean"}}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const db=new Database(":memory:");try{db.exec("create table wanted(kind text, name text); create table actual(kind text, name text)");const files=[fixture.base+"_bg.wasm",fixture.base+".js",fixture.base+".d.ts",fixture.base+"_bg.wasm.d.ts"];for(const name of files){db.query("insert into wanted values (?,?)").run("declared",name);db.query("insert into wanted values (?,?)").run("files",name)}for(const name of ["package.json",".gitignore"])db.query("insert into wanted values (?,?)").run("files",name);for(const row of fixture.cases){db.exec("delete from actual");for(const name of row.files)db.query("insert into actual values (?,?)").run("files",name);for(const name of row.declared)db.query("insert into actual values (?,?)").run("declared",name);const diff=db.query("select (select count(*) from (select kind,name from wanted except select kind,name from actual)) + (select count(*) from (select kind,name from actual except select kind,name from wanted)) as n").get() as {n:number};const oracle=row.name===fixture.name&&diff.n===0&&row.files.length===6&&row.declared.length===4;expect(oracle,row.label).toBe(row.accept);expect(exactPreparedRendererPackageV1({packageName:row.name,files:row.files,declaredFiles:row.declared},fixture.name,fixture.base),row.label).toBe(oracle)}}finally{db.close()}
});

test("retained reader refuses forged invocation and cut before opening",async()=>{
 const {withRetainedRepositoryWasmPackageV1}=await import("../../../../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🕸️wasm/👓️reading/🟦️.ts");let called=false;await expect(withRetainedRepositoryWasmPackageV1(Object.freeze({}) as never,Object.freeze({signal:new AbortController().signal}) as never,Object.freeze({sourceDigest:"0".repeat(64)}),{version:1,sourceOwner:"fixture"},async()=>{called=true})).rejects.toThrow();expect(called).toBe(false);
});

test("the retained reader forwards the manifest roster independently of stored files", () => {
 const source = readFileSync(new URL("../../../../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🕸️wasm/👓️reading/🟦️.ts", import.meta.url), "utf8");
 const tree = ts.createSourceFile("wasm-package.ts", source, ts.ScriptTarget.Latest, true);
 let initializer: ts.Expression | undefined;
 const visit = (node: ts.Node): void => {
  if (ts.isVariableDeclaration(node) && node.name.getText(tree) === "package_") initializer = node.initializer;
  ts.forEachChild(node, visit);
 };
 visit(tree);
 expect(initializer).toBeDefined();
 const project = new Script(initializer!.getText(tree));
 const valid = fixture.cases.find((row) => row.accept)!;
 const manifest = {name: valid.name, files: [...valid.declared]};
 const artifact = {files: valid.files};
 const retained = project.runInNewContext({artifact, manifest});
 expect(retained.declaredFiles).toEqual(valid.declared);
 expect(retained.files).toEqual(valid.files);
 expect(Object.isFrozen(retained.declaredFiles)).toBe(true);
 manifest.files.pop();
 expect(exactPreparedRendererPackageV1(retained, fixture.name, fixture.base)).toBe(true);
 expect(exactPreparedRendererPackageV1(project.runInNewContext({artifact, manifest}), fixture.name, fixture.base)).toBe(false);
});
