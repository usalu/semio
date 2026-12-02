import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};
import {withCheckedWasmPackageFileV1} from "../🟦️.ts";

test("wasm reader retains its exact member digest in the group task",()=>{
 const path=new URL("../🟦️.ts",import.meta.url),source=ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];const visit=(node:ts.Node)=>{if(ts.isCallExpression(node))calls.push(node);ts.forEachChild(node,visit);};visit(source);
 const group=calls.find(row=>row.expression.getText(source)==="withRepositoryArtifactGroupV1");expect(group).toBeDefined();const input=group!.arguments[0]!.getText(source);expect(input).toContain("retainFileDigests:true");expect(input).toContain("requests:[");
 expect(calls.some(row=>row.expression.getText(source)==="withRepositoryArtifactGroupTaskV1")).toBe(true);expect(source.text).toContain("fileDigests:artifact.fileDigests");
 const db=new Database(":memory:");try{expect((db.query("select json_extract(?, '$.expected.digestField') field").get(JSON.stringify(fixture)) as {field:string}).field).toBe("fileDigests");}finally{db.close();}
});

test("checked package file refuses a copied or foreign custody token",async()=>{
 await expect(withCheckedWasmPackageFileV1({} as never,"foreign",new AbortController().signal,async()=>{})).rejects.toThrow("Live original WASM package");
});
